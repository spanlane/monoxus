use super::{ComponentDoc, CssVarDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const COLLAPSIBLE_DOC: ComponentDoc = ComponentDoc {
    slug: "collapsible",
    title: "Collapsible",
    description: "An interactive disclosure component which expands and collapses a panel of content.",
    keywords: "collapsible disclosure expand collapse panel hidden-until-found",
    anatomy: "use monoxus::Collapsible;\n\nrsx! {\n    Collapsible::Root { default_open: false,\n        Collapsible::Trigger { \"Toggle details\" }\n        Collapsible::Content { \"Hidden details\" }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/collapsible/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/",
    aria_label: "WAI-ARIA Disclosure Pattern",
    parts: &[
        PartDoc {
            name: "CollapsibleRoot",
            description: "Root container managing open/closed disclosure state and context (also aliased as Collapsible).",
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
                    name: "data-disabled",
                    values: "\"\"",
                    description: "Present when disabled is true.",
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
                description: "Disables this trigger independently of CollapsibleRoot.",
            }],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-state",
                    values: "\"open\" | \"closed\"",
                    description: "Current open state.",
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
            name: "CollapsibleContent",
            description: "Panel element revealed when open, with presence retention and measured dimension CSS custom properties.",
            props: &[
                PropDoc {
                    name: "force_mount",
                    type_simple: "bool",
                    type_full: "bool",
                    default: Some("false"),
                    required: false,
                    description: "Keeps the content mounted in the DOM when closed.",
                },
                PropDoc {
                    name: "hidden_until_found",
                    type_simple: "bool",
                    type_full: "bool",
                    default: Some("false"),
                    required: false,
                    description: "Uses hidden=\"until-found\" instead of hidden=\"true\" when force-mounted and closed.",
                },
            ],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-state",
                    values: "\"open\" | \"closed\"",
                    description: "Current open state.",
                },
                DataAttrDoc {
                    name: "data-disabled",
                    values: "\"\"",
                    description: "Present when the root is disabled.",
                },
            ],
            css_vars: &[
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
                    description: "Radix compatibility alias for measured content height.",
                },
                CssVarDoc {
                    name: "--radix-collapsible-content-width",
                    description: "Radix compatibility alias for measured content width.",
                },
            ],
        },
    ],
    keyboard: &[KeyboardDoc {
        key: "Enter / Space",
        description: "Toggles the collapsible open/closed state when trigger is focused.",
    }],
};
