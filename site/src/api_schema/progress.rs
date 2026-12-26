use super::{ComponentDoc, DataAttrDoc, PartDoc, PropDoc};

pub(super) const PROGRESS_DOC: ComponentDoc = ComponentDoc {
    slug: "progress",
    title: "Progress",
    description: "Displays an indicator showing the completion progress of a task, supporting determinate and indeterminate states.",
    keywords: "progress progressbar loading indicator indeterminate determinate aria-valuenow",
    anatomy: "use monoxus::Progress;\n\nrsx! {\n    Progress {\n        Progress::Label {}\n        Progress::Value {}\n        Progress::Track {\n            Progress::Indicator {}\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/progress/mod.rs",
    parts: &[
        PartDoc {
            name: "ProgressRoot",
            description: "Progress bar container publishing WAI-ARIA range attributes and progress state context.",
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
                    description: "Present when status is Progress::Status::Indeterminate.",
                },
                DataAttrDoc {
                    name: "data-progressing",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Progressing.",
                },
                DataAttrDoc {
                    name: "data-complete",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Complete.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ProgressTrack",
            description: "Visual rail container framing Progress::Indicator.",
            props: &[],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-progress-track",
                    values: "\"\"",
                    description: "Present on the progress track element.",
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
                    description: "Present when status is Progress::Status::Indeterminate.",
                },
                DataAttrDoc {
                    name: "data-progressing",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Progressing.",
                },
                DataAttrDoc {
                    name: "data-complete",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Complete.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ProgressIndicator",
            description: "Visual fill element mirroring progress state and sized proportionally when determinate.",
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
                    description: "Present when status is Progress::Status::Indeterminate.",
                },
                DataAttrDoc {
                    name: "data-progressing",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Progressing.",
                },
                DataAttrDoc {
                    name: "data-complete",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Complete.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ProgressLabel",
            description: "Accessible label automatically linked to the progress root via aria-labelledby.",
            props: &[],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-progress-label",
                    values: "\"\"",
                    description: "Present on the progress label element.",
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
                    description: "Present when status is Progress::Status::Indeterminate.",
                },
                DataAttrDoc {
                    name: "data-progressing",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Progressing.",
                },
                DataAttrDoc {
                    name: "data-complete",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Complete.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ProgressValue",
            description: "Text readout displaying the formatted percentage when determinate or custom render output.",
            props: &[PropDoc {
                name: "render",
                type_simple: "Callback<(Option<String>, Option<f64>), Element>",
                type_full: "Option<Callback<(Option<String>, Option<f64>), Element>>",
                default: None,
                required: false,
                description: "Custom render callback receiving (formatted_value, raw_value).",
            }],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-progress-value",
                    values: "\"\"",
                    description: "Present on the progress value element.",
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
                    description: "Present when status is Progress::Status::Indeterminate.",
                },
                DataAttrDoc {
                    name: "data-progressing",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Progressing.",
                },
                DataAttrDoc {
                    name: "data-complete",
                    values: "\"\"",
                    description: "Present when status is Progress::Status::Complete.",
                },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[],
};
