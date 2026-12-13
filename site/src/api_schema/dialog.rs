use super::{ComponentDoc, CssVarDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const DIALOG_TRIGGER_PART: PartDoc = PartDoc {
    name: "DialogTrigger",
    description: "Button that opens the dialog and receives restored focus on close.",
    props: &[
        PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Prevents opening the dialog when true." },
        PropDoc { name: "handle", type_simple: "DialogHandleProp", type_full: "monoxus::foundation::overlay::DialogHandleProp", default: None, required: false, description: "Optional detached overlay handle for driving a DialogRoot outside its subtree." },
        PropDoc { name: "payload", type_simple: "OverlayPayload", type_full: "Option<monoxus::foundation::overlay::OverlayPayload>", default: None, required: false, description: "Optional payload attached to the handle when this trigger opens the dialog." },
        PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before dialog open; call prevent_default() to veto opening." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current dialog open state." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true; omitted when enabled." },
    ],
    css_vars: &[],
};

pub(super) const DIALOG_PORTAL_PART: PartDoc = PartDoc {
    name: "DialogPortal",
    description: "Teleports dialog overlay and content to a PortalHost.",
    props: &[
        PropDoc { name: "host", type_simple: "PortalHost", type_full: "Option<PortalHost>", default: Some("PortalHost::Default"), required: false, description: "Target portal host override." },
        PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Renders portal children inline without teleporting when true." },
        PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the portal mounted even when closed." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-portal-anchor", values: "\"\"", description: "Marker on the inline anchor wrapper used for portal teleportation." },
        DataAttrDoc { name: "data-portal-host", values: "\"inline\" | \"default\" | <id>", description: "Resolved portal host target." },
    ],
    css_vars: &[],
};

pub(super) const DIALOG_OVERLAY_PART: PartDoc = PartDoc {
    name: "DialogOverlay",
    description: "Backdrop layer rendered behind DialogContent.",
    props: &[
        PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the overlay mounted and visible to CSS when closed." },
        PropDoc { name: "keep_mounted", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the DOM node mounted with the `hidden` attribute after exit animations complete." },
        PropDoc { name: "force_render", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Renders the overlay backdrop even for nested dialogs that normally suppress duplicate backdrops." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current dialog open state." },
        DataAttrDoc { name: "data-overlay", values: "\"true\"", description: "Identifies the modal backdrop element." },
        DataAttrDoc { name: "data-starting-style", values: "\"\"", description: "Present on the first enter frame before settling to idle for CSS entry transitions." },
        DataAttrDoc { name: "data-ending-style", values: "\"\"", description: "Present while an exit transition is running." },
    ],
    css_vars: &[],
};

pub(super) const DIALOG_CONTENT_PART: PartDoc = PartDoc {
    name: "DialogContent",
    description: "Main dialog container with role=\"dialog\", focus management, dismiss policies, and transition status hooks.",
    props: &[
        PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the content mounted when closed." },
        PropDoc { name: "keep_mounted", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the DOM node mounted with the `hidden` attribute after closing." },
        PropDoc { name: "open_focus", type_simple: "DialogOpenFocusPolicy", type_full: "Option<monoxus::dialog::DialogOpenFocusPolicy>", default: Some("DialogOpenFocusPolicy::FirstFocusable"), required: false, description: "Focus policy applied when the dialog opens." },
        PropDoc { name: "close_focus", type_simple: "DialogCloseFocusPolicy", type_full: "Option<monoxus::dialog::DialogCloseFocusPolicy>", default: Some("DialogCloseFocusPolicy::Trigger"), required: false, description: "Focus restoration policy when the dialog closes." },
        PropDoc { name: "scroll_lock", type_simple: "DialogScrollLockPolicy", type_full: "Option<monoxus::dialog::DialogScrollLockPolicy>", default: Some("enabled() (Modal) / disabled() (NonModal)"), required: false, description: "Document scroll lock policy while open." },
        PropDoc { name: "outside_interaction", type_simple: "DialogOutsideInteractionPolicy", type_full: "Option<monoxus::dialog::DialogOutsideInteractionPolicy>", default: Some("modal_default() / non_modal_default()"), required: false, description: "Controls whether outside clicks or focus dismiss the dialog." },
        PropDoc { name: "prevent_body_pointer_events", type_simple: "bool", type_full: "Option<bool>", default: Some("true (Modal) / false (NonModal)"), required: false, description: "Blocks pointer events on body while modal dialog is open." },
        PropDoc { name: "escape_key_down_behavior", type_simple: "DismissBehavior", type_full: "Option<monoxus::foundation::overlay::DismissBehavior>", default: Some("DismissBehavior::Close"), required: false, description: "4-way policy controlling Escape key dismissal (Close | Ignore | DeferOtherwiseClose | DeferOtherwiseIgnore)." },
        PropDoc { name: "interact_outside_behavior", type_simple: "DismissBehavior", type_full: "Option<monoxus::foundation::overlay::DismissBehavior>", default: Some("DismissBehavior::Close"), required: false, description: "4-way policy controlling outside-interaction dismissal." },
        PropDoc { name: "on_open_auto_focus", type_simple: "EventHandler<OpenAutoFocusEvent>", type_full: "Option<EventHandler<OpenAutoFocusEvent>>", default: None, required: false, description: "Preventable callback invoked before initial focus moves inside the dialog." },
        PropDoc { name: "on_close_auto_focus", type_simple: "EventHandler<CloseAutoFocusEvent>", type_full: "Option<EventHandler<CloseAutoFocusEvent>>", default: None, required: false, description: "Preventable callback invoked before restoring focus on close." },
        PropDoc { name: "on_escape_key_down", type_simple: "EventHandler<EscapeKeyDownEvent>", type_full: "Option<EventHandler<EscapeKeyDownEvent>>", default: None, required: false, description: "Preventable callback invoked when Escape is pressed." },
        PropDoc { name: "on_pointer_down_outside", type_simple: "EventHandler<PointerDownOutsideEvent>", type_full: "Option<EventHandler<PointerDownOutsideEvent>>", default: None, required: false, description: "Preventable callback invoked on outside pointer down." },
        PropDoc { name: "on_interact_outside", type_simple: "EventHandler<InteractOutsideEvent>", type_full: "Option<EventHandler<InteractOutsideEvent>>", default: None, required: false, description: "Preventable callback invoked on any outside pointer or focus interaction." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current dialog open state." },
        DataAttrDoc { name: "data-starting-style", values: "\"\"", description: "Present on the initial enter frame before settling to idle." },
        DataAttrDoc { name: "data-ending-style", values: "\"\"", description: "Present while closing exit animations are active." },
        DataAttrDoc { name: "data-nested", values: "\"\"", description: "Present when this dialog is nested inside an ancestor DialogRoot or AlertDialogRoot." },
        DataAttrDoc { name: "data-nested-dialog-open", values: "\"\"", description: "Present when one or more descendant dialogs are currently open." },
    ],
    css_vars: &[
        CssVarDoc { name: "--nested-dialogs", description: "Number of currently open descendant dialogs stacked above this dialog." },
    ],
};

pub(super) const DIALOG_TITLE_PART: PartDoc = PartDoc {
    name: "DialogTitle",
    description: "Accessible heading (<h2>) automatically linked via aria-labelledby.",
    props: &[],
    data_attrs: &[],
    css_vars: &[],
};

pub(super) const DIALOG_DESCRIPTION_PART: PartDoc = PartDoc {
    name: "DialogDescription",
    description: "Accessible description (<p>) automatically linked via aria-describedby.",
    props: &[],
    data_attrs: &[],
    css_vars: &[],
};

pub(super) const DIALOG_DOC: ComponentDoc = ComponentDoc {
    slug: "dialog",
    title: "Dialog",
    description: "Modal and non-modal dialog overlay with focus trapping, scroll lock, 4-way dismiss policies, CSS transition hooks, and ARIA relationships.",
    keywords: "dialog modal overlay portal focus trap dismiss alertdialog keep_mounted transition",
    anatomy: "use monoxus::Dialog;\n\nrsx! {\n    Dialog::Root {\n        Dialog::Trigger { \"Open\" }\n        Dialog::Portal {\n            Dialog::Overlay {}\n            Dialog::Content {\n                Dialog::Title { \"Title\" }\n                Dialog::Description { \"Description\" }\n                Dialog::Close { \"Close\" }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-overlays-core/src/dialog/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/",
    aria_label: "WAI-ARIA Dialog (Modal) Pattern",
    parts: &[
        PartDoc {
            name: "DialogRoot",
            description: "Non-DOM fragment provider managing dialog open state, lifecycle callbacks, and context for descendant parts.",
            props: &[
                PropDoc { name: "open", type_simple: "bool", type_full: "Option<bool>", default: None, required: false, description: "Controlled open state value." },
                PropDoc { name: "default_open", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Initial open state when uncontrolled." },
                PropDoc { name: "on_open_change", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Callback invoked when open state changes." },
                PropDoc { name: "on_open_change_details", type_simple: "EventHandler<ChangeEvent<bool>>", type_full: "Option<EventHandler<ChangeEvent<bool>>>", default: None, required: false, description: "Callback invoked with full ChangeEvent details (reason, source, cancelation) when open state changes." },
                PropDoc { name: "on_open_change_complete", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Callback invoked after open/close presence transitions complete." },
                PropDoc { name: "mode", type_simple: "DialogMode", type_full: "Option<monoxus::dialog::DialogMode> (Modal | NonModal)", default: Some("DialogMode::Modal"), required: false, description: "Modal or non-modal dialog behavior." },
                PropDoc { name: "handle", type_simple: "DialogHandleProp", type_full: "monoxus::foundation::overlay::DialogHandleProp", default: None, required: false, description: "Optional detached overlay handle connecting external triggers or imperative open/close control." },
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
            name: "DialogClose",
            description: "Button that closes the dialog and restores focus to the trigger.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables the close button when true." },
                PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before closing; call prevent_default() to veto close." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current dialog open state." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true; omitted when enabled." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "Tab / Shift+Tab", description: "Cycles focus within DialogContent when modal." },
        KeyboardDoc { key: "Escape", description: "Closes the dialog and restores focus to DialogTrigger." },
    ],
};
