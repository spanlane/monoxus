use super::{ComponentDoc, DataAttrDoc, PartDoc, PropDoc};

pub(super) const LABEL_DOC: ComponentDoc = ComponentDoc {
    slug: "label",
    title: "Label",
    description: "Accessible form label that associates with controls via `for` or Field context and suppresses text selection on double-click.",
    keywords: "label form input htmlFor accessibility field control",
    anatomy: "use monoxus::Label;\n\nrsx! {\n    Label {\n        r#for: \"email\",\n        \"Email address\"\n    }\n    input { id: \"email\", r#type: \"email\" }\n}",
    source_path: "crates/monoxus-dom-forms/src/label.rs",
    aria_url: "https://developer.mozilla.org/en-US/docs/Web/HTML/Element/label",
    aria_label: "MDN <label> Element",
    parts: &[PartDoc {
        name: "Label",
        description: "Root `<label>` element with double-click text-selection suppression and Field context integration (also aliased as LabelRoot).",
        props: &[
            PropDoc {
                name: "r#for",
                type_simple: "String",
                type_full: "Option<String>",
                default: None,
                required: false,
                description: "ID of the associated form control; falls back to Field or FieldControl context when omitted.",
            },
            PropDoc {
                name: "invalid",
                type_simple: "bool",
                type_full: "Option<bool>",
                default: None,
                required: false,
                description: "Overrides invalid state; sets data-invalid when true (defaults to Field context).",
            },
            PropDoc {
                name: "disabled",
                type_simple: "bool",
                type_full: "Option<bool>",
                default: None,
                required: false,
                description: "Overrides disabled state; sets data-disabled when true (defaults to Field context).",
            },
            PropDoc {
                name: "required",
                type_simple: "bool",
                type_full: "Option<bool>",
                default: None,
                required: false,
                description: "Overrides required state; sets data-required when true (defaults to Field context).",
            },
            PropDoc {
                name: "on_mouse_down",
                type_simple: "EventHandler<MouseEvent>",
                type_full: "Option<EventHandler<MouseEvent>>",
                default: None,
                required: false,
                description: "Invoked on mousedown on the label (skipped for nested interactive targets).",
            },
        ],
        data_attrs: &[
            DataAttrDoc {
                name: "data-label-root",
                values: "\"\"",
                description: "Present on the label element.",
            },
            DataAttrDoc {
                name: "data-invalid",
                values: "\"\"",
                description: "Present when invalid is true.",
            },
            DataAttrDoc {
                name: "data-disabled",
                values: "\"\"",
                description: "Present when disabled is true.",
            },
            DataAttrDoc {
                name: "data-required",
                values: "\"\"",
                description: "Present when required is true.",
            },
        ],
        css_vars: &[],
    }],
    keyboard: &[],
};
