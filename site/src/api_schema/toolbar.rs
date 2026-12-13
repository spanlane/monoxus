use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const TOOLBAR_DOC: ComponentDoc = ComponentDoc {
    slug: "toolbar",
    title: "Toolbar",
    description: "Accessible container grouping action buttons, links, separators, and single/multiple toggle groups under a single roving-focus tab stop.",
    keywords: "toolbar actions editor formatting toggle group button link separator roving focus",
    anatomy: "use monoxus::Toolbar;\nuse monoxus::toolbar::ToolbarToggleGroupMode;\n\nrsx! {\n    Toolbar::Root {\n        Toolbar::ToggleGroup {\n            r#type: ToolbarToggleGroupMode::Multiple,\n            Toolbar::ToggleItem { value: \"bold\", \"B\" }\n            Toolbar::ToggleItem { value: \"italic\", \"I\" }\n        }\n        Toolbar::Separator {}\n        Toolbar::Button { \"Share\" }\n        Toolbar::Link { href: \"#docs\", \"Docs\" }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/toolbar/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/",
    aria_label: "WAI-ARIA Toolbar Pattern",
    parts: &[
        PartDoc {
            name: "ToolbarRoot",
            description: "Toolbar container (<div role=\"toolbar\">) providing shared orientation, direction, and unified roving focus for all toolbar items.",
            props: &[
                PropDoc { name: "orientation", type_simple: "Orientation", type_full: "monoxus::foundation::shared::Orientation (Horizontal | Vertical)", default: Some("Orientation::Horizontal"), required: false, description: "Toolbar layout and arrow-key navigation axis." },
                PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<monoxus::foundation::shared::Direction> (Ltr | Rtl)", default: Some("Direction::Ltr"), required: false, description: "Reading direction override; falls back to DirectionProvider context." },
                PropDoc { name: "loop_focus", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Wraps roving keyboard focus from the last item back to the first." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current toolbar orientation." },
                DataAttrDoc { name: "data-toolbar-root", values: "\"\"", description: "Identifies the toolbar root element." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ToolbarButton",
            description: "Action button participating in the toolbar's roving focus sequence.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables click activation and skips the button during roving focus." },
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Optional stable roving-focus key override." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Orientation inherited from ToolbarRoot." },
                DataAttrDoc { name: "data-toolbar-button", values: "\"\"", description: "Identifies a toolbar button." },
                DataAttrDoc { name: "data-toolbar-item", values: "\"\"", description: "Shared marker for all focusable toolbar items." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ToolbarLink",
            description: "Anchor element (`<a>`) participating in toolbar roving focus with Space-key activation support.",
            props: &[
                PropDoc { name: "href", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Destination URL for the anchor." },
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Optional stable roving-focus key override." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Orientation inherited from ToolbarRoot." },
                DataAttrDoc { name: "data-toolbar-link", values: "\"\"", description: "Identifies a toolbar link." },
                DataAttrDoc { name: "data-toolbar-item", values: "\"\"", description: "Shared marker for all focusable toolbar items." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ToolbarSeparator",
            description: "Visual divider between toolbar sections with orthogonal aria-orientation (or role=\"none\" when decorative).",
            props: &[
                PropDoc { name: "decorative", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Hides the separator from the accessibility tree via role=\"none\" when true." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Separator orientation (orthogonal to ToolbarRoot)." },
                DataAttrDoc { name: "data-separator-root", values: "\"\"", description: "Identifies the separator element." },
                DataAttrDoc { name: "data-toolbar-separator", values: "\"\"", description: "Identifies a toolbar separator." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ToolbarToggleGroup",
            description: "Group of single-select or multi-select toggle items sharing the enclosing toolbar's roving focus.",
            props: &[
                PropDoc { name: "r#type", type_simple: "ToolbarToggleGroupMode", type_full: "monoxus::toolbar::ToolbarToggleGroupMode (Single | Multiple)", default: Some("ToolbarToggleGroupMode::Single"), required: false, description: "Selection mode allowing either one active item or multiple active items." },
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled active value in Single mode." },
                PropDoc { name: "default_value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial active value when uncontrolled in Single mode." },
                PropDoc { name: "on_value_change", type_simple: "EventHandler<String>", type_full: "Option<EventHandler<String>>", default: None, required: false, description: "Callback invoked when the active value changes in Single mode." },
                PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<String>>", type_full: "Option<EventHandler<ChangeEvent<String>>>", default: None, required: false, description: "Callback invoked when the active value changes in Single mode, providing a ChangeEvent with value and change provenance." },
                PropDoc { name: "values", type_simple: "Vec<String>", type_full: "Option<Vec<String>>", default: None, required: false, description: "Controlled active values in Multiple mode." },
                PropDoc { name: "default_values", type_simple: "Vec<String>", type_full: "Option<Vec<String>>", default: None, required: false, description: "Initial active values when uncontrolled in Multiple mode." },
                PropDoc { name: "on_values_change", type_simple: "EventHandler<Vec<String>>", type_full: "Option<EventHandler<Vec<String>>>", default: None, required: false, description: "Callback invoked when the active values change in Multiple mode." },
                PropDoc { name: "on_values_change_details", type_simple: "EventHandler<ChangeEvent<Vec<String>>>", type_full: "Option<EventHandler<ChangeEvent<Vec<String>>>>", default: None, required: false, description: "Callback invoked when the active values change in Multiple mode, providing a ChangeEvent with values and change provenance." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables all toggle items within this group." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Orientation inherited from ToolbarRoot." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
                DataAttrDoc { name: "data-toolbar-group", values: "\"\"", description: "Identifies a toolbar toggle group." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ToolbarToggleItem",
            description: "Toggle button inside ToolbarToggleGroup emitting aria-checked (Single) or aria-pressed (Multiple) and participating in toolbar roving focus.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "String", default: None, required: true, description: "Unique value identifying this toggle item within its ToolbarToggleGroup." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables this toggle item." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"on\" | \"off\"", description: "Current toggled state of the item." },
                DataAttrDoc { name: "data-value", values: "<value>", description: "Configured string value of the toggle item." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the item or its group is disabled." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Orientation inherited from ToolbarRoot." },
                DataAttrDoc { name: "data-toolbar-group-item", values: "\"\"", description: "Identifies a toolbar toggle item." },
                DataAttrDoc { name: "data-toolbar-item", values: "\"\"", description: "Shared marker for all focusable toolbar items." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "ArrowRight / ArrowLeft", description: "Moves roving focus across toolbar items in horizontal orientation (RTL-aware)." },
        KeyboardDoc { key: "ArrowDown / ArrowUp", description: "Moves roving focus across toolbar items in vertical orientation." },
        KeyboardDoc { key: "Home / End", description: "Moves roving focus to the first or last enabled toolbar item." },
        KeyboardDoc { key: "Space", description: "Activates focused ToolbarLink and toggles focused ToolbarToggleItem." },
    ],
};
