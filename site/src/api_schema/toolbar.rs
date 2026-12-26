use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const TOOLBAR_DOC: ComponentDoc = ComponentDoc {
    slug: "toolbar",
    title: "Toolbar",
    description: "Accessible container grouping action buttons, links, inputs, separators, and grouped controls under a single roving-focus tab stop.",
    keywords: "toolbar actions editor formatting group button link input separator roving focus",
    anatomy: "use monoxus::Toolbar;\n\nrsx! {\n    Toolbar {\n        Toolbar::Button {}\n        Toolbar::Link {}\n        Toolbar::Separator {}\n        Toolbar::Group {\n            Toolbar::Button {}\n        }\n        Toolbar::Input {}\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/toolbar/mod.rs",
    parts: &[
        PartDoc {
            name: "ToolbarRoot",
            description: "Toolbar container (<div role=\"toolbar\">) providing shared orientation, direction, cascading disabled state, and unified roving focus for all toolbar items.",
            props: &[
                PropDoc { name: "orientation", type_simple: "Toolbar::Orientation", type_full: "monoxus::Toolbar::Orientation (Horizontal | Vertical)", default: Some("Toolbar::Orientation::Horizontal"), required: false, description: "Toolbar layout and arrow-key navigation axis." },
                PropDoc { name: "dir", type_simple: "Toolbar::Direction", type_full: "Option<monoxus::Toolbar::Direction> (Ltr | Rtl)", default: Some("Toolbar::Direction::Ltr"), required: false, description: "Reading direction override; falls back to DirectionProvider context." },
                PropDoc { name: "loop_focus", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Wraps roving keyboard focus from the last item back to the first." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables all toolbar buttons, groups, inputs, and toggle groups (Toolbar::Link remains enabled)." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current toolbar orientation." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
                DataAttrDoc { name: "data-toolbar-root", values: "\"\"", description: "Identifies the toolbar root element." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ToolbarButton",
            description: "Action button participating in the toolbar's roving focus sequence with configurable disabled focusability.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables click and keyboard activation." },
                PropDoc { name: "focusable_when_disabled", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Keeps the button reachable via arrow-key roving focus when disabled (emitting aria-disabled and data-focusable)." },
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Optional stable roving-focus key override." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
                DataAttrDoc { name: "data-focusable", values: "\"\"", description: "Present when focusable_when_disabled is true." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Orientation inherited from Toolbar." },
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
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Orientation inherited from Toolbar." },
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
                PropDoc { name: "orientation", type_simple: "Separator::Orientation", type_full: "Option<monoxus::Separator::Orientation>", default: None, required: false, description: "Optional explicit orientation override; defaults perpendicular to Toolbar." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Separator orientation (orthogonal to Toolbar by default)." },
                DataAttrDoc { name: "data-separator-root", values: "\"\"", description: "Identifies the separator element." },
                DataAttrDoc { name: "data-toolbar-separator", values: "\"\"", description: "Identifies a toolbar separator." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ToolbarGroup",
            description: "Logical group container (<div role=\"group\">) propagating disabled state to nested Toolbar::Button, Toolbar::Input, and ToggleGroup controls.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables all buttons, inputs, and toggle items within this group." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Orientation inherited from Toolbar." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the group or enclosing Toolbar is disabled." },
                DataAttrDoc { name: "data-toolbar-group", values: "\"\"", description: "Identifies a toolbar group container." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ToolbarInput",
            description: "Native <input> participating in toolbar roving focus with caret-boundary arrow isolation and select-all on focus.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables editing and input interaction." },
                PropDoc { name: "focusable_when_disabled", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Keeps the input reachable via arrow-key roving focus when disabled." },
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled input value." },
                PropDoc { name: "default_value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial uncontrolled input value." },
                PropDoc { name: "placeholder", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Placeholder text shown when the input is empty." },
                PropDoc { name: "r#type", type_simple: "String", type_full: "Option<String>", default: Some("\"text\""), required: false, description: "Native HTML input type attribute." },
                PropDoc { name: "on_input", type_simple: "EventHandler<FormEvent>", type_full: "Option<EventHandler<FormEvent>>", default: None, required: false, description: "Called when the input value changes." },
                PropDoc { name: "on_change", type_simple: "EventHandler<FormEvent>", type_full: "Option<EventHandler<FormEvent>>", default: None, required: false, description: "Called when the input value is committed." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Orientation inherited from Toolbar." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the input, its group, or Toolbar is disabled." },
                DataAttrDoc { name: "data-focusable", values: "\"\"", description: "Present when focusable_when_disabled is true." },
                DataAttrDoc { name: "data-toolbar-input", values: "\"\"", description: "Identifies a toolbar input." },
                DataAttrDoc { name: "data-toolbar-item", values: "\"\"", description: "Shared marker for all focusable toolbar items." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "ArrowRight / ArrowLeft", description: "Moves roving focus across toolbar items in horizontal orientation (RTL-aware); inside Toolbar::Input, moves the text caret and roves to the adjacent item at caret boundaries." },
        KeyboardDoc { key: "ArrowDown / ArrowUp", description: "Moves roving focus across toolbar items in vertical orientation." },
        KeyboardDoc { key: "Home / End", description: "Moves roving focus to the first or last focusable toolbar item (or moves caret inside enabled Toolbar::Input)." },
        KeyboardDoc { key: "Enter", description: "Activates the focused Toolbar::Button, Toolbar::Link, or toggle item." },
        KeyboardDoc { key: "Space", description: "Activates focused Toolbar::Link and toggles focused toggle items." },
    ],
};
