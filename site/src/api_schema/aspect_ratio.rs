use super::{ComponentDoc, DataAttrDoc, PartDoc, PropDoc};

pub(super) const ASPECT_RATIO_DOC: ComponentDoc = ComponentDoc {
    slug: "aspect-ratio",
    title: "Aspect Ratio",
    description: "Displays content within a fixed width-to-height ratio using a padding-bottom wrapper and an absolutely inset root container.",
    keywords: "aspect ratio media image video container 16:9 4:3 square layout",
    anatomy: "use monoxus::AspectRatio;\n\nrsx! {\n    AspectRatio {\n        ratio: 16.0 / 9.0,\n        div { \"16:9 content\" }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/aspect_ratio.rs",
    aria_url: "https://developer.mozilla.org/en-US/docs/Web/CSS/aspect-ratio",
    aria_label: "MDN CSS aspect-ratio",
    parts: &[PartDoc {
        name: "AspectRatio",
        description: "Outer ratio wrapper and inner absolutely inset container (also aliased as AspectRatioRoot).",
        props: &[PropDoc {
            name: "ratio",
            type_simple: "f64",
            type_full: "f64",
            default: Some("1.0"),
            required: false,
            description: "Desired width-to-height ratio (for example 16.0 / 9.0).",
        }],
        data_attrs: &[
            DataAttrDoc {
                name: "data-aspect-ratio-wrapper",
                values: "\"\"",
                description: "Present on the outer padding wrapper element.",
            },
            DataAttrDoc {
                name: "data-radix-aspect-ratio-wrapper",
                values: "\"\"",
                description: "Radix compatibility marker present on the outer wrapper element.",
            },
            DataAttrDoc {
                name: "data-aspect-ratio-root",
                values: "\"\"",
                description: "Present on the inner inset root element.",
            },
        ],
        css_vars: &[],
    }],
    keyboard: &[],
};
