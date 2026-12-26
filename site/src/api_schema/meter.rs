use super::{ComponentDoc, DataAttrDoc, PartDoc, PropDoc};

pub(super) const METER_DOC: ComponentDoc = ComponentDoc {
    slug: "meter",
    title: "Meter",
    description: "Graphical display of a scalar measurement within a known range using the WAI-ARIA `meter` role.",
    keywords: "meter gauge measurement range storage quota aria-valuenow",
    anatomy: "use monoxus::Meter;\n\nrsx! {\n    Meter {\n        Meter::Label {}\n        Meter::Value {}\n        Meter::Track {\n            Meter::Indicator {}\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/meter/mod.rs",
    parts: &[
        PartDoc {
            name: "MeterRoot",
            description: "Root meter container publishing ARIA range attributes and compound meter context.",
            props: &[
                PropDoc {
                    name: "min",
                    type_simple: "f64",
                    type_full: "f64",
                    default: Some("0.0"),
                    required: false,
                    description: "Lower bound of the measured range.",
                },
                PropDoc {
                    name: "value",
                    type_simple: "f64",
                    type_full: "f64",
                    default: Some("0.0"),
                    required: false,
                    description: "Current scalar measurement value.",
                },
                PropDoc {
                    name: "max",
                    type_simple: "f64",
                    type_full: "f64",
                    default: Some("100.0"),
                    required: false,
                    description: "Upper bound of the measured range.",
                },
                PropDoc {
                    name: "get_aria_value_text",
                    type_simple: "Callback<(String, f64), String>",
                    type_full: "Option<Callback<(String, f64), String>>",
                    default: None,
                    required: false,
                    description: "Callback receiving (formatted_value, raw_value) to produce a custom aria-valuetext string.",
                },
            ],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-meter-root",
                    values: "\"\"",
                    description: "Present on the meter root element.",
                },
                DataAttrDoc {
                    name: "data-min",
                    values: "<number>",
                    description: "Formatted minimum range value.",
                },
                DataAttrDoc {
                    name: "data-value",
                    values: "<number>",
                    description: "Formatted current meter value.",
                },
                DataAttrDoc {
                    name: "data-max",
                    values: "<number>",
                    description: "Formatted maximum range value.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "MeterLabel",
            description: "Accessible label automatically linked to the meter root via aria-labelledby.",
            props: &[],
            data_attrs: &[DataAttrDoc {
                name: "data-meter-label",
                values: "\"\"",
                description: "Present on the meter label element.",
            }],
            css_vars: &[],
        },
        PartDoc {
            name: "MeterTrack",
            description: "Visual rail container framing Meter::Indicator.",
            props: &[],
            data_attrs: &[DataAttrDoc {
                name: "data-meter-track",
                values: "\"\"",
                description: "Present on the meter track element.",
            }],
            css_vars: &[],
        },
        PartDoc {
            name: "MeterIndicator",
            description: "Visual bar sized proportionally to the clamped percentage within [min, max].",
            props: &[],
            data_attrs: &[DataAttrDoc {
                name: "data-meter-indicator",
                values: "\"\"",
                description: "Present on the meter indicator element.",
            }],
            css_vars: &[],
        },
        PartDoc {
            name: "MeterValue",
            description: "Text readout displaying the formatted percentage or custom render output.",
            props: &[PropDoc {
                name: "render",
                type_simple: "Callback<(String, f64), Element>",
                type_full: "Option<Callback<(String, f64), Element>>",
                default: None,
                required: false,
                description: "Custom render callback receiving (formatted_value, raw_value).",
            }],
            data_attrs: &[DataAttrDoc {
                name: "data-meter-value",
                values: "\"\"",
                description: "Present on the meter value element.",
            }],
            css_vars: &[],
        },
    ],
    keyboard: &[],
};
