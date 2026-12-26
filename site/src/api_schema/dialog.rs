use super::{ComponentDoc, CssVarDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const DIALOG_TRIGGER_PART: PartDoc = PartDoc {
    name: "DialogTrigger",
    description: "Button that opens the dialog and receives restored focus on close.",
    props: &[
        PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Prevents opening the dialog when true." },
        PropDoc { name: "handle", type_simple: "Dialog::HandleProp", type_full: "monoxus::Dialog::HandleProp", default: None, required: false, description: "Optional detached overlay handle for driving a Dialog outside its subtree." },
        PropDoc { name: "payload", type_simple: "OverlayPayload", type_full: "Option<monoxus::foundation::overlay::OverlayPayload>", default: None, required: false, description: "Optional payload attached to the handle when this trigger opens the dialog." },
        PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before dialog open; call prevent_default() to veto opening." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current dialog open state." },
        DataAttrDoc { name: "data-open", values: "\"\"", description: "Present when the dialog is open." },
        DataAttrDoc { name: "data-closed", values: "\"\"", description: "Present when the dialog is closed." },
        DataAttrDoc { name: "data-popup-open", values: "\"\"", description: "Present when this trigger is the active trigger keeping the dialog popup open." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true; omitted when enabled." },
    ],
    css_vars: &[],
};

pub(super) const DIALOG_PORTAL_PART: PartDoc = PartDoc {
    name: "DialogPortal",
    description: "Teleports dialog backdrop, viewport, and popup to a PortalHost.",
    props: &[
        PropDoc { name: "host", type_simple: "PortalHost", type_full: "Option<PortalHost>", default: Some("PortalHost::Default"), required: false, description: "Target portal host override." },
        PropDoc { name: "container", type_simple: "PortalHost", type_full: "Option<PortalHost>", default: None, required: false, description: "Alias for target portal host override." },
        PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Renders portal children inline without teleporting when true." },
        PropDoc { name: "keep_mounted", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps portal children mounted in the DOM with `hidden` when closed." },
        PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the portal mounted even when closed." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-portal-anchor", values: "\"\"", description: "Marker on the inline anchor wrapper used for portal teleportation." },
        DataAttrDoc { name: "data-portal-host", values: "\"inline\" | \"default\" | <id>", description: "Resolved portal host target." },
    ],
    css_vars: &[],
};

pub(super) const DIALOG_BACKDROP_PART: PartDoc = PartDoc {
    name: "DialogBackdrop",
    description: "Canonical backdrop layer rendered behind Dialog::Viewport.",
    props: &[
        PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the backdrop mounted and visible to CSS when closed." },
        PropDoc { name: "keep_mounted", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the DOM node mounted with the `hidden` attribute after exit animations complete." },
        PropDoc { name: "force_render", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Renders the backdrop even for nested dialogs that normally suppress duplicate backdrops." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current dialog open state." },
        DataAttrDoc { name: "data-open", values: "\"\"", description: "Present while the dialog is open." },
        DataAttrDoc { name: "data-closed", values: "\"\"", description: "Present while the dialog is closed." },
        DataAttrDoc { name: "data-starting-style", values: "\"\"", description: "Present on the first enter frame before settling to idle for CSS entry transitions." },
        DataAttrDoc { name: "data-ending-style", values: "\"\"", description: "Present while an exit transition is running." },
    ],
    css_vars: &[],
};

pub(super) const DIALOG_VIEWPORT_PART: PartDoc = PartDoc {
    name: "DialogViewport",
    description: "Positioning container (`role=\"presentation\"`) wrapping Dialog::Popup for centered or scrollable dialog layouts.",
    props: &[
        PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the viewport mounted when closed." },
        PropDoc { name: "keep_mounted", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the viewport mounted with `hidden` after closing." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current dialog open state." },
        DataAttrDoc { name: "data-open", values: "\"\"", description: "Present while the dialog is open." },
        DataAttrDoc { name: "data-closed", values: "\"\"", description: "Present while the dialog is closed." },
        DataAttrDoc { name: "data-nested", values: "\"\"", description: "Present when this dialog is nested inside an ancestor Dialog or AlertDialog." },
        DataAttrDoc { name: "data-nested-dialog-open", values: "\"\"", description: "Present when one or more descendant dialogs are currently open." },
        DataAttrDoc { name: "data-starting-style", values: "\"\"", description: "Present on the initial enter frame before settling to idle." },
        DataAttrDoc { name: "data-ending-style", values: "\"\"", description: "Present while closing exit animations are active." },
    ],
    css_vars: &[],
};

const DIALOG_POPUP_PROPS: &[PropDoc] = &[
    PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the popup mounted when closed." },
    PropDoc { name: "keep_mounted", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the DOM node mounted with the `hidden` attribute after closing." },
    PropDoc { name: "initial_focus", type_simple: "Dialog::OpenFocusPolicy", type_full: "Option<monoxus::Dialog::OpenFocusPolicy>", default: Some("Dialog::OpenFocusPolicy::FirstFocusable"), required: false, description: "initial focus policy applied when the dialog opens; takes precedence over `open_focus`." },
    PropDoc { name: "final_focus", type_simple: "Dialog::CloseFocusPolicy", type_full: "Option<monoxus::Dialog::CloseFocusPolicy>", default: Some("Dialog::CloseFocusPolicy::Trigger"), required: false, description: "final focus restoration policy when the dialog closes; takes precedence over `close_focus`." },
    PropDoc { name: "open_focus", type_simple: "Dialog::OpenFocusPolicy", type_full: "Option<monoxus::Dialog::OpenFocusPolicy>", default: Some("Dialog::OpenFocusPolicy::FirstFocusable"), required: false, description: "Compat alias for `initial_focus`." },
    PropDoc { name: "close_focus", type_simple: "Dialog::CloseFocusPolicy", type_full: "Option<monoxus::Dialog::CloseFocusPolicy>", default: Some("Dialog::CloseFocusPolicy::Trigger"), required: false, description: "Compat alias for `final_focus`." },
    PropDoc { name: "scroll_lock", type_simple: "Dialog::ScrollLockPolicy", type_full: "Option<monoxus::Dialog::ScrollLockPolicy>", default: Some("enabled() (Modal) / disabled() (NonModal | TrapFocus)"), required: false, description: "Document scroll lock policy while open." },
    PropDoc { name: "outside_interaction", type_simple: "Dialog::OutsideInteractionPolicy", type_full: "Option<monoxus::Dialog::OutsideInteractionPolicy>", default: Some("modal_default() / non_modal_default()"), required: false, description: "Controls whether outside clicks or focus dismiss the dialog." },
    PropDoc { name: "prevent_body_pointer_events", type_simple: "bool", type_full: "Option<bool>", default: Some("true (Modal) / false (NonModal | TrapFocus)"), required: false, description: "Blocks pointer events on body while modal dialog is open." },
    PropDoc { name: "escape_key_down_behavior", type_simple: "DismissBehavior", type_full: "Option<monoxus::foundation::overlay::DismissBehavior>", default: Some("DismissBehavior::Close"), required: false, description: "4-way policy controlling Escape key dismissal (Close | Ignore | DeferOtherwiseClose | DeferOtherwiseIgnore)." },
    PropDoc { name: "interact_outside_behavior", type_simple: "DismissBehavior", type_full: "Option<monoxus::foundation::overlay::DismissBehavior>", default: Some("DismissBehavior::Close"), required: false, description: "4-way policy controlling outside-interaction dismissal." },
    PropDoc { name: "on_open_auto_focus", type_simple: "EventHandler<OpenAutoFocusEvent>", type_full: "Option<EventHandler<OpenAutoFocusEvent>>", default: None, required: false, description: "Preventable callback invoked before initial focus moves inside the dialog." },
    PropDoc { name: "on_close_auto_focus", type_simple: "EventHandler<CloseAutoFocusEvent>", type_full: "Option<EventHandler<CloseAutoFocusEvent>>", default: None, required: false, description: "Preventable callback invoked before restoring focus on close." },
    PropDoc { name: "on_escape_key_down", type_simple: "EventHandler<EscapeKeyDownEvent>", type_full: "Option<EventHandler<EscapeKeyDownEvent>>", default: None, required: false, description: "Preventable callback invoked when Escape is pressed." },
    PropDoc { name: "on_pointer_down_outside", type_simple: "EventHandler<PointerDownOutsideEvent>", type_full: "Option<EventHandler<PointerDownOutsideEvent>>", default: None, required: false, description: "Preventable callback invoked on outside pointer down." },
    PropDoc { name: "on_interact_outside", type_simple: "EventHandler<InteractOutsideEvent>", type_full: "Option<EventHandler<InteractOutsideEvent>>", default: None, required: false, description: "Preventable callback invoked on any outside pointer or focus interaction." },
];

const DIALOG_POPUP_DATA_ATTRS: &[DataAttrDoc] = &[
    DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current dialog open state." },
    DataAttrDoc { name: "data-open", values: "\"\"", description: "Present while the dialog is open." },
    DataAttrDoc { name: "data-closed", values: "\"\"", description: "Present while the dialog is closed." },
    DataAttrDoc { name: "data-starting-style", values: "\"\"", description: "Present on the initial enter frame before settling to idle." },
    DataAttrDoc { name: "data-ending-style", values: "\"\"", description: "Present while closing exit animations are active." },
    DataAttrDoc { name: "data-nested", values: "\"\"", description: "Present when this dialog is nested inside an ancestor Dialog or AlertDialog." },
    DataAttrDoc { name: "data-nested-dialog-open", values: "\"\"", description: "Present when one or more descendant dialogs are currently open." },
];

const DIALOG_POPUP_CSS_VARS: &[CssVarDoc] = &[
    CssVarDoc { name: "--nested-dialogs", description: "Number of currently open descendant dialogs stacked above this dialog." },
];

pub(super) const DIALOG_POPUP_PART: PartDoc = PartDoc {
    name: "DialogPopup",
    description: "Canonical dialog container (`role=\"dialog\"` or `role=\"alertdialog\"`) with focus management, dismiss policies, and transition status hooks.",
    props: DIALOG_POPUP_PROPS,
    data_attrs: DIALOG_POPUP_DATA_ATTRS,
    css_vars: DIALOG_POPUP_CSS_VARS,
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

pub(super) const DIALOG_CLOSE_PART: PartDoc = PartDoc {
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
};

pub(super) const DIALOG_DOC: ComponentDoc = ComponentDoc {
    slug: "dialog",
    title: "Dialog",
    description: "Modal and non-modal dialog overlay with Backdrop/Viewport/Popup architecture, focus trapping, scroll lock, 4-way dismiss policies, CSS transition hooks, and ARIA relationships.",
    keywords: "dialog modal overlay backdrop viewport popup portal focus trap dismiss alertdialog keep_mounted transition",
    anatomy: "use monoxus::Dialog;\n\nrsx! {\n    Dialog {\n        Dialog::Trigger {}\n        Dialog::Portal {\n            Dialog::Backdrop {}\n            Dialog::Viewport {\n                Dialog::Popup {\n                    Dialog::Title {}\n                    Dialog::Description {}\n                    Dialog::Close {}\n                }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-overlays-core/src/dialog/mod.rs",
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
                PropDoc { name: "modal", type_simple: "Dialog::Mode", type_full: "Option<monoxus::Dialog::Mode> (Modal | NonModal | TrapFocus)", default: Some("Dialog::Mode::Modal"), required: false, description: "modality mode: Modal, NonModal, or TrapFocus; takes precedence over `mode`." },
                PropDoc { name: "mode", type_simple: "Dialog::Mode", type_full: "Option<monoxus::Dialog::Mode> (Modal | NonModal | TrapFocus)", default: Some("Dialog::Mode::Modal"), required: false, description: "Compat modality prop bridged to `modal`." },
                PropDoc { name: "disable_pointer_dismissal", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables dismissing the dialog via outside pointer interactions while keeping Escape active." },
                PropDoc { name: "trigger_id", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled active trigger ID for detached multi-trigger handles." },
                PropDoc { name: "default_trigger_id", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial active trigger ID when uncontrolled and paired with a detached handle." },
                PropDoc { name: "handle", type_simple: "Dialog::HandleProp", type_full: "monoxus::Dialog::HandleProp", default: None, required: false, description: "Optional detached overlay handle connecting external triggers or imperative open/close control." },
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
        KeyboardDoc { key: "Tab / Shift + Tab", description: "Cycles focus within Dialog::Popup when modal is Modal or TrapFocus." },
        KeyboardDoc { key: "Escape", description: "Closes the dialog and restores focus to Dialog::Trigger." },
    ],
};
