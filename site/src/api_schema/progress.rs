use super::{ComponentDoc, DataAttrDoc, PartDoc, PropDoc};

pub(super) const PROGRESS_DOC: ComponentDoc = ComponentDoc {
    slug: "progress",
    title: "Progress",
    description: "Displays an indicator showing the completion progress of a task, supporting determinate and indeterminate states.",
    keywords: "progress progressbar loading indicator indeterminate determinate aria-valuenow",
    anatomy: "use monoxus::Progress;\n\nrsx! {\n    Progress::Root { value: Some(66.0), max: 100.0,\n        Progress::Indicator { style: \"width: 66%\" }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/progress/mod.rs",
    aria_url: "https://www.w3.org/TR/wai-aria-1.2/#progressbar",
    aria_label: "WAI-ARIA Progressbar Role",
    parts: &[
        PartDoc {
            name: "ProgressRoot",
            description: "Progress bar container publishing WAI-ARIA range attributes and progress state context (also aliased as Progress).",
            props: &[
                PropDoc {
                    name: "value",
                    type_simple: "f64",
                    type_full: "Option<f64>",
                    default: None,
                    required: false,
                    description: "Current progress value; None represents an indeterminate progress bar.",
                },
                PropDoc {
                    name: "min",
                    type_simple: "f64",
                    type_full: "f64",
                    default: Some("0.0"),
                    required: false,
                    description: "Minimum progress value.",
                },
                PropDoc {
                    name: "max",
                    type_simple: "f64",
                    type_full: "f64",
                    default: Some("100.0"),
                    required: false,
                    description: "Maximum progress value.",
                },
                PropDoc {
                    name: "get_value_label",
                    type_simple: "Callback<(f64, f64), String>",
                    type_full: "Option<Callback<(f64, f64), String>>",
                    default: None,
                    required: false,
                    description: "Callback receiving (value, max) to produce a custom aria-valuetext string.",
                },
                PropDoc {
                    name: "loaded_state_alias",
                    type_simple: "bool",
                    type_full: "bool",
                    default: Some("false"),
                    required: false,
                    description: "When true, emits data-state=\"loaded\" instead of \"complete\" at 100%.",
                },
            ],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-progress-root",
                    values: "\"\"",
                    description: "Present on the progress root element.",
                },
                DataAttrDoc {
                    name: "data-state",
                    values: "\"indeterminate\" | \"loading\" | \"complete\" | \"loaded\"",
                    description: "Current completion state (\"loaded\" when loaded_state_alias is true).",
                },
                DataAttrDoc {
                    name: "data-value",
                    values: "<number>",
                    description: "Current value (omitted when indeterminate).",
                },
                DataAttrDoc {
                    name: "data-max",
                    values: "<number>",
                    description: "Maximum value.",
                },
                DataAttrDoc {
                    name: "data-min",
                    values: "<number>",
                    description: "Minimum value.",
                },
                DataAttrDoc {
                    name: "data-indeterminate",
                    values: "\"\"",
                    description: "Present when value is None.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ProgressIndicator",
            description: "Visual fill element mirroring the progress state and numeric data attributes (also aliased as Indicator).",
            props: &[],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-progress-indicator",
                    values: "\"\"",
                    description: "Present on the indicator element.",
                },
                DataAttrDoc {
                    name: "data-state",
                    values: "\"indeterminate\" | \"loading\" | \"complete\" | \"loaded\"",
                    description: "Mirrors the owning progress root state.",
                },
                DataAttrDoc {
                    name: "data-value",
                    values: "<number>",
                    description: "Current value (omitted when indeterminate).",
                },
                DataAttrDoc {
                    name: "data-max",
                    values: "<number>",
                    description: "Maximum value.",
                },
                DataAttrDoc {
                    name: "data-min",
                    values: "<number>",
                    description: "Minimum value.",
                },
                DataAttrDoc {
                    name: "data-indeterminate",
                    values: "\"\"",
                    description: "Present when value is None.",
                },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[],
};
