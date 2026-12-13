use super::{ComponentDoc, PartDoc, PropDoc};

pub(super) const ACCESSIBLE_ICON_DOC: ComponentDoc = ComponentDoc {
    slug: "accessible-icon",
    title: "Accessible Icon",
    description: "Makes decorative icons accessible to assistive technology by hiding the visual icon and rendering a visually hidden label.",
    keywords: "accessible icon svg screen reader visually hidden a11y label",
    anatomy: "use monoxus::AccessibleIcon;\n\nrsx! {\n    AccessibleIcon {\n        label: \"Close\",\n        svg { /* icon paths */ }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/accessible_icon.rs",
    aria_url: "https://www.w3.org/WAI/tutorials/images/functional/",
    aria_label: "WAI Functional Images",
    parts: &[PartDoc {
        name: "AccessibleIcon",
        description: "Wrapper pairing a hidden visual icon with a VisuallyHidden accessible label (also aliased as AccessibleIconRoot).",
        props: &[PropDoc {
            name: "label",
            type_simple: "String",
            type_full: "String",
            default: None,
            required: true,
            description: "Accessible label text announced by screen readers via VisuallyHidden.",
        }],
        data_attrs: &[],
        css_vars: &[],
    }],
    keyboard: &[],
};
