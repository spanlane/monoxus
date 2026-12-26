use super::{ComponentDoc, DataAttrDoc, PartDoc, PropDoc};

pub(super) const SEPARATOR_DOC: ComponentDoc = ComponentDoc {
    slug: "separator",
    title: "Separator",
    description: "Visually or semantically separates content along a horizontal or vertical axis.",
    keywords: "separator divider hr rule horizontal vertical decorative",
    anatomy: "use monoxus::Separator;\n\nrsx! {\n    Separator {}\n}",
    source_path: "crates/monoxus-dom-navigation/src/separator.rs",
    parts: &[PartDoc {
        name: "Separator",
        description: "Semantic or decorative divider element.",
        props: &[
            PropDoc {
                name: "orientation",
                type_simple: "Separator::Orientation",
                type_full: "monoxus::Separator::Orientation (Horizontal | Vertical)",
                default: Some("Separator::Orientation::Horizontal"),
                required: false,
                description: "Axis of the divider.",
            },
            PropDoc {
                name: "decorative",
                type_simple: "bool",
                type_full: "bool",
                default: Some("false"),
                required: false,
                description: "When true, marks the divider as purely visual (role=\"none\", no aria-orientation).",
            },
        ],
        data_attrs: &[
            DataAttrDoc {
                name: "data-separator-root",
                values: "\"\"",
                description: "Present on the separator element.",
            },
            DataAttrDoc {
                name: "data-orientation",
                values: "\"horizontal\" | \"vertical\"",
                description: "Reflects the configured orientation.",
            },
        ],
        css_vars: &[],
    }],
    keyboard: &[],
};
