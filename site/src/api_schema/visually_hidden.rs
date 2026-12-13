use super::{ComponentDoc, DataAttrDoc, PartDoc};

pub(super) const VISUALLY_HIDDEN_DOC: ComponentDoc = ComponentDoc {
    slug: "visually-hidden",
    title: "Visually Hidden",
    description: "Screen-reader-only wrapper that hides content visually via accessible clipping styles while keeping it exposed to assistive technology.",
    keywords: "visually hidden sr-only screen reader accessibility a11y clip",
    anatomy: "use monoxus::VisuallyHidden;\n\nrsx! {\n    button {\n        \"★\"\n        VisuallyHidden { \"Add to favorites\" }\n    }\n}",
    source_path: "crates/monoxus-dom-foundation/src/visually_hidden.rs",
    aria_url: "https://www.w3.org/WAI/tutorials/forms/labels/#hiding-the-label-element",
    aria_label: "WAI Hiding Label Elements Technique",
    parts: &[
        PartDoc {
            name: "VisuallyHidden",
            description: "Inline <span> container hiding children visually while keeping them readable by screen readers.",
            props: &[],
            data_attrs: &[
                DataAttrDoc { name: "data-visually-hidden-root", values: "\"\"", description: "Identifies the visually hidden element." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[],
};
