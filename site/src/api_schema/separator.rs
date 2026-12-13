use super::{ComponentDoc, DataAttrDoc, PartDoc, PropDoc};

pub(super) const SEPARATOR_DOC: ComponentDoc = ComponentDoc {
    slug: "separator",
    title: "Separator",
    description: "Visually or semantically separates content along a horizontal or vertical axis.",
    keywords: "separator divider hr rule horizontal vertical decorative",
    anatomy: "use monoxus::Separator;\nuse monoxus::separator::SeparatorOrientation;\n\nrsx! {\n    Separator { orientation: SeparatorOrientation::Horizontal }\n    Separator { orientation: SeparatorOrientation::Vertical, decorative: true }\n}",
    source_path: "crates/monoxus-dom-navigation/src/separator.rs",
    aria_url: "https://www.w3.org/TR/wai-aria-1.2/#separator",
    aria_label: "WAI-ARIA Separator Role",
    parts: &[PartDoc {
        name: "Separator",
        description: "Semantic or decorative divider element (also aliased as SeparatorRoot).",
        props: &[
            PropDoc {
                name: "orientation",
                type_simple: "SeparatorOrientation",
                type_full: "monoxus::separator::SeparatorOrientation (Horizontal | Vertical)",
                default: Some("SeparatorOrientation::Horizontal"),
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
