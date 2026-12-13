use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const TOGGLE_DOC: ComponentDoc = ComponentDoc {
    slug: "toggle",
    title: "Toggle",
    description: "A two-state button that can be either pressed (on) or unpressed (off).",
    keywords: "toggle button pressed aria-pressed state toolbar",
    anatomy: "use monoxus::Toggle;\n\nrsx! {\n    Toggle {\n        default_pressed: false,\n        \"Bold\"\n    }\n}",
    source_path: "crates/monoxus-dom-forms/src/toggle.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/button/",
    aria_label: "WAI-ARIA Toggle Button Pattern",
    parts: &[PartDoc {
        name: "Toggle",
        description: "Two-state toggle button root element (also aliased as ToggleRoot).",
        props: &[
            PropDoc {
                name: "pressed",
                type_simple: "bool",
                type_full: "Option<bool>",
                default: None,
                required: false,
                description: "Controlled pressed state.",
            },
            PropDoc {
                name: "default_pressed",
                type_simple: "bool",
                type_full: "bool",
                default: Some("false"),
                required: false,
                description: "Initial pressed state when uncontrolled.",
            },
            PropDoc {
                name: "on_pressed_change",
                type_simple: "EventHandler<bool>",
                type_full: "Option<EventHandler<bool>>",
                default: None,
                required: false,
                description: "Invoked when the pressed state changes.",
            },
            PropDoc {
                name: "on_pressed_change_details",
                type_simple: "EventHandler<ChangeEvent<bool>>",
                type_full: "Option<EventHandler<ChangeEvent<bool>>>",
                default: None,
                required: false,
                description: "Invoked when the pressed state changes, providing a ChangeEvent with pressed state and change provenance.",
            },
            PropDoc {
                name: "disabled",
                type_simple: "bool",
                type_full: "bool",
                default: Some("false"),
                required: false,
                description: "Prevents interaction and sets disabled and data-disabled.",
            },
            PropDoc {
                name: "invalid",
                type_simple: "bool",
                type_full: "Option<bool>",
                default: None,
                required: false,
                description: "Overrides invalid state; sets aria-invalid=\"true\" and data-invalid.",
            },
        ],
        data_attrs: &[
            DataAttrDoc {
                name: "data-toggle-root",
                values: "\"\"",
                description: "Present on the toggle button element.",
            },
            DataAttrDoc {
                name: "data-state",
                values: "\"on\" | \"off\"",
                description: "Current pressed state of the toggle.",
            },
            DataAttrDoc {
                name: "data-disabled",
                values: "\"\"",
                description: "Present when disabled is true.",
            },
            DataAttrDoc {
                name: "data-invalid",
                values: "\"\"",
                description: "Present when invalid is true.",
            },
        ],
        css_vars: &[],
    }],
    keyboard: &[KeyboardDoc {
        key: "Enter / Space",
        description: "Toggles the pressed state when focused.",
    }],
};
