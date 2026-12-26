use super::{ComponentDoc, CssVarDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const COLLAPSIBLE_DOC: ComponentDoc = ComponentDoc {
    slug: "collapsible",
    title: "Collapsible",
    description: "An interactive disclosure component which expands and collapses a panel of content.",
    keywords: "collapsible disclosure expand collapse panel hidden-until-found",
    anatomy: "use monoxus::Collapsible;\n\nrsx! {\n    Collapsible {\n        Collapsible::Trigger {}\n        Collapsible::Panel {}\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/collapsible/mod.rs",
    parts: &[
        PartDoc {
            name: "CollapsibleRoot",
            description: "Root container managing open/closed disclosure state and context.",
            props: &[
                PropDoc {
                    name: "open",
                    type_simple: "bool",
                    type_full: "Option<bool>",
                    default: None,
                    required: false,
                    description: "Controlled open state of the collapsible panel.",
                },
                PropDoc {
                    name: "default_open",
                    type_simple: "bool",
                    type_full: "bool",
                    default: Some("false"),
                    required: false,
                    description: "Initial open state when uncontrolled.",
                },
                PropDoc {
                    name: "disabled",
                    type_simple: "bool",
                    type_full: "bool",
                    default: Some("false"),
                    required: false,
                    description: "Prevents toggling when true.",
                },
                PropDoc {
                    name: "on_open_change",
                    type_simple: "EventHandler<bool>",
                    type_full: "Option<EventHandler<bool>>",
                    default: None,
                    required: false,
                    description: "Invoked when the open state changes.",
                },
                PropDoc {
                    name: "on_open_change_details",
                    type_simple: "EventHandler<ChangeEvent<bool>>",
                    type_full: "Option<EventHandler<ChangeEvent<bool>>>",
                    default: None,
                    required: false,
                    description: "Invoked when the open state changes, providing a ChangeEvent with open state and change provenance.",
                },
            ],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-state",
                    values: "\"open\" | \"closed\"",
                    description: "Current open state.",
                },
                DataAttrDoc {
                    name: "data-open",
                    values: "\"\"",
                    description: "Present when the collapsible panel is open.",
                },
                DataAttrDoc {
                    name: "data-closed",
                    values: "\"\"",
                    description: "Present when the collapsible panel is closed.",
                },
                DataAttrDoc {
                    name: "data-disabled",
                    values: "\"\"",
                    description: "Present when disabled is true.",
                },
                DataAttrDoc {
                    name: "data-starting-style",
                    values: "\"\"",
                    description: "Present on the initial open frame to seed entry transitions.",
                },
                DataAttrDoc {
                    name: "data-ending-style",
                    values: "\"\"",
                    description: "Present while closing exit transitions are active.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CollapsibleTrigger",
            description: "Button element that toggles the collapsible panel.",
            props: &[PropDoc {
                name: "disabled",
                type_simple: "bool",
                type_full: "bool",
                default: Some("false"),
                required: false,
                description: "Disables this trigger independently of Collapsible.",
            }],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-state",
                    values: "\"open\" | \"closed\"",
                    description: "Current open state.",
                },
                DataAttrDoc {
                    name: "data-panel-open",
                    values: "\"\"",
                    description: "Present when the associated collapsible panel is open.",
                },
                DataAttrDoc {
                    name: "data-disabled",
                    values: "\"\"",
                    description: "Present when the trigger or root is disabled.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CollapsiblePanel",
            description: "Canonical collapsible panel revealed when open, with presence retention, hidden-until-found searchability, and measured dimension CSS custom properties.",
            props: &[
                PropDoc {
                    name: "force_mount",
                    type_simple: "bool",
                    type_full: "bool",
                    default: Some("false"),
                    required: false,
                    description: "Keeps the panel mounted in the DOM when closed.",
                },
                PropDoc {
                    name: "keep_mounted",
                    type_simple: "bool",
                    type_full: "bool",
                    default: Some("false"),
                    required: false,
                    description: "Keeps the panel mounted in the DOM with hidden=\"true\" when closed.",
                },
                PropDoc {
                    name: "hidden_until_found",
                    type_simple: "bool",
                    type_full: "bool",
                    default: Some("false"),
                    required: false,
                    description: "Uses hidden=\"until-found\" when closed so browser find-in-page can search and automatically open the panel.",
                },
            ],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-state",
                    values: "\"open\" | \"closed\"",
                    description: "Current open state.",
                },
                DataAttrDoc {
                    name: "data-open",
                    values: "\"\"",
                    description: "Present when the panel is open.",
                },
                DataAttrDoc {
                    name: "data-closed",
                    values: "\"\"",
                    description: "Present when the panel is closed.",
                },
                DataAttrDoc {
                    name: "data-disabled",
                    values: "\"\"",
                    description: "Present when the root is disabled.",
                },
                DataAttrDoc {
                    name: "data-starting-style",
                    values: "\"\"",
                    description: "Present on the initial open frame to seed 2-rAF height transitions from 0.",
                },
                DataAttrDoc {
                    name: "data-ending-style",
                    values: "\"\"",
                    description: "Present while closing exit transitions are active.",
                },
            ],
            css_vars: &[
                CssVarDoc {
                    name: "--collapsible-panel-height",
                    description: "Measured height of the collapsible panel.",
                },
                CssVarDoc {
                    name: "--collapsible-panel-width",
                    description: "Measured width of the collapsible panel.",
                },
                CssVarDoc {
                    name: "--monoxus-collapsible-content-height",
                    description: "Measured height of the collapsible content.",
                },
                CssVarDoc {
                    name: "--monoxus-collapsible-content-width",
                    description: "Measured width of the collapsible content.",
                },
                CssVarDoc {
                    name: "--radix-collapsible-content-height",
                    description: "Compatibility alias for measured content height.",
                },
                CssVarDoc {
                    name: "--radix-collapsible-content-width",
                    description: "Compatibility alias for measured content width.",
                },
            ],
        },
    ],
    keyboard: &[KeyboardDoc {
        key: "Enter / Space",
        description: "Toggles the collapsible open/closed state when trigger is focused.",
    }],
};
