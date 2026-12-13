use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const TABS_DOC: ComponentDoc = ComponentDoc {
    slug: "tabs",
    title: "Tabs",
    description: "Accessible tabbed interface with roving focus, horizontal/vertical orientation, RTL support, and automatic or manual activation.",
    keywords: "tabs tablist tabpanel roving focus orientation activation",
    anatomy: "use monoxus::Tabs;\n\nrsx! {\n    Tabs::Root { default_value: \"account\",\n        Tabs::List {\n            Tabs::Trigger { value: \"account\", \"Account\" }\n            Tabs::Trigger { value: \"password\", \"Password\" }\n        }\n        Tabs::Content { value: \"account\", \"Account settings\" }\n        Tabs::Content { value: \"password\", \"Password settings\" }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/tabs/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/tabs/",
    aria_label: "WAI-ARIA Tabs Pattern",
    parts: &[
        PartDoc {
            name: "TabsRoot",
            description: "Root container managing active tab value, orientation, direction, disabled state, and activation mode.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled active tab value." },
                PropDoc { name: "default_value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial active tab value when uncontrolled." },
                PropDoc { name: "on_value_change", type_simple: "EventHandler<String>", type_full: "Option<EventHandler<String>>", default: None, required: false, description: "Called when the active tab changes." },
                PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<String>>", type_full: "Option<EventHandler<ChangeEvent<String>>>", default: None, required: false, description: "Called when the active tab changes, providing a ChangeEvent with tab value and change provenance." },
                PropDoc { name: "orientation", type_simple: "TabsOrientation", type_full: "Option<TabsOrientation>", default: Some("TabsOrientation::Horizontal"), required: false, description: "Layout and keyboard navigation orientation." },
                PropDoc { name: "dir", type_simple: "TabsDirection", type_full: "Option<TabsDirection>", default: Some("DirectionContext / Ltr"), required: false, description: "Reading direction override (Ltr or Rtl)." },
                PropDoc { name: "activation_mode", type_simple: "TabsActivationMode", type_full: "Option<TabsActivationMode>", default: Some("TabsActivationMode::Automatic"), required: false, description: "Automatic activates on focus; Manual requires Enter/Space/click." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables all tab triggers and keyboard navigation." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current tabs orientation." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true; omitted when enabled." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "TabsList",
            description: "Tablist container (role=\"tablist\") coordinating roving focus across TabsTrigger children.",
            props: &[
                PropDoc { name: "loop_focus", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Wraps keyboard focus from last trigger to first." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current tabs orientation." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when TabsRoot is disabled." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "TabsTrigger",
            description: "Tab button (role=\"tab\") that activates its matching TabsContent.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "String", default: None, required: true, description: "Unique value matching a TabsContent." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables this tab and skips it in roving focus." },
                PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before tab activation; call prevent_default() to veto activation." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"active\" | \"inactive\"", description: "Whether this tab is currently active." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current tabs orientation." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true; omitted when enabled." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "TabsContent",
            description: "Tab panel (role=\"tabpanel\") rendered when its matching tab is active.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "String", default: None, required: true, description: "Matching value of the controlling TabsTrigger." },
                PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the panel mounted in the DOM when inactive." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"active\" | \"inactive\"", description: "Whether this panel is currently active." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current tabs orientation." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "Tab", description: "Moves focus into the active TabsTrigger or into the active TabsContent." },
        KeyboardDoc { key: "ArrowRight / ArrowLeft", description: "Moves focus between horizontal tabs (RTL-aware)." },
        KeyboardDoc { key: "ArrowDown / ArrowUp", description: "Moves focus between vertical tabs." },
        KeyboardDoc { key: "Home / End", description: "Moves focus to the first or last enabled tab." },
        KeyboardDoc { key: "Space / Enter", description: "Activates the focused tab (required in Manual activation mode)." },
    ],
};
