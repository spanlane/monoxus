use super::{ComponentDoc, CssVarDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const TABS_DOC: ComponentDoc = ComponentDoc {
    slug: "tabs",
    title: "Tabs",
    description: "Accessible tabbed interface with roving focus, sliding indicator CSS variables, directional panel transitions, horizontal/vertical orientation, RTL support, and manual or automatic activation.",
    keywords: "tabs tablist tabpanel indicator roving focus orientation activation",
    anatomy: "use monoxus::Tabs;\n\nrsx! {\n    Tabs {\n        Tabs::List {\n            Tabs::Tab {}\n            Tabs::Indicator {}\n        }\n        Tabs::Panel {}\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/tabs/mod.rs",
    parts: &[
        PartDoc {
            name: "TabsRoot",
            description: "Root container managing active tab value, orientation, direction, disabled state, activation direction, and activation mode.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled active tab value." },
                PropDoc { name: "default_value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial active tab value when uncontrolled." },
                PropDoc { name: "on_value_change", type_simple: "EventHandler<String>", type_full: "Option<EventHandler<String>>", default: None, required: false, description: "Called when the active tab changes." },
                PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<String>>", type_full: "Option<EventHandler<ChangeEvent<String>>>", default: None, required: false, description: "Called when the active tab changes, providing a ChangeEvent with tab value and change provenance." },
                PropDoc { name: "orientation", type_simple: "Tabs::Orientation", type_full: "Option<Tabs::Orientation>", default: Some("Tabs::Orientation::Horizontal"), required: false, description: "Layout and keyboard navigation orientation." },
                PropDoc { name: "dir", type_simple: "Tabs::Direction", type_full: "Option<Tabs::Direction>", default: Some("DirectionContext / Ltr"), required: false, description: "Reading direction override (Ltr or Rtl)." },
                PropDoc { name: "activation_mode", type_simple: "Tabs::ActivationMode", type_full: "Option<Tabs::ActivationMode>", default: Some("Tabs::ActivationMode::Manual"), required: false, description: "Compatibility prop controlling Automatic vs Manual activation when Tabs::List activate_on_focus is omitted." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables all tabs and keyboard navigation." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current tabs orientation." },
                DataAttrDoc { name: "data-activation-direction", values: "\"left\" | \"right\" | \"up\" | \"down\" | \"none\"", description: "Direction from the previously active tab to the newly active tab." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true; omitted when enabled." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "TabsList",
            description: "Tablist container (role=\"tablist\") coordinating roving focus across Tabs::Tab children and measuring Tabs::Indicator geometry.",
            props: &[
                PropDoc { name: "loop_focus", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Wraps keyboard focus from the last tab back to the first." },
                PropDoc { name: "activate_on_focus", type_simple: "bool", type_full: "Option<bool>", default: Some("false"), required: false, description: "When true, moving keyboard focus onto a tab immediately activates it; when false, Enter or Space is required." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current tabs orientation." },
                DataAttrDoc { name: "data-activation-direction", values: "\"left\" | \"right\" | \"up\" | \"down\" | \"none\"", description: "Direction from the previously active tab to the newly active tab." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when Tabs is disabled." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "TabsTab",
            description: "Tab control (role=\"tab\") that activates its matching Tabs::Panel.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "String", default: None, required: true, description: "Unique value matching a Tabs::Panel." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables this tab and skips it in roving focus." },
                PropDoc { name: "native_button", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Whether the rendered element is a native <button>; set to false when composing a non-button element such as an anchor via child." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-active", values: "\"\"", description: "Present when this tab is currently active." },
                DataAttrDoc { name: "data-state", values: "\"active\" | \"inactive\"", description: "Whether this tab is currently active." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current tabs orientation." },
                DataAttrDoc { name: "data-activation-direction", values: "\"left\" | \"right\" | \"up\" | \"down\" | \"none\"", description: "Direction from the previously active tab to the newly active tab." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true; omitted when enabled." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "TabsIndicator",
            description: "Presentation indicator (role=\"presentation\") positioned over the active Tabs::Tab via live --active-tab-* CSS custom properties.",
            props: &[],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current tabs orientation." },
                DataAttrDoc { name: "data-activation-direction", values: "\"left\" | \"right\" | \"up\" | \"down\" | \"none\"", description: "Direction from the previously active tab to the newly active tab." },
            ],
            css_vars: &[
                CssVarDoc { name: "--active-tab-left", description: "Left offset of the active tab relative to Tabs::List." },
                CssVarDoc { name: "--active-tab-right", description: "Right offset of the active tab relative to Tabs::List." },
                CssVarDoc { name: "--active-tab-top", description: "Top offset of the active tab relative to Tabs::List." },
                CssVarDoc { name: "--active-tab-bottom", description: "Bottom offset of the active tab relative to Tabs::List." },
                CssVarDoc { name: "--active-tab-width", description: "Measured width of the active tab." },
                CssVarDoc { name: "--active-tab-height", description: "Measured height of the active tab." },
            ],
        },
        PartDoc {
            name: "TabsPanel",
            description: "Tab panel (role=\"tabpanel\") rendered when its matching Tabs::Tab is active, with presence transition hooks.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "String", default: None, required: true, description: "Matching value of the controlling Tabs::Tab." },
                PropDoc { name: "keep_mounted", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the panel mounted in the DOM with hidden and inert attributes when inactive." },
                PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Compatibility alias for keep_mounted." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"active\" | \"inactive\"", description: "Whether this panel is currently active." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current tabs orientation." },
                DataAttrDoc { name: "data-activation-direction", values: "\"left\" | \"right\" | \"up\" | \"down\" | \"none\"", description: "Direction from the previously active tab to the newly active tab." },
                DataAttrDoc { name: "data-hidden", values: "\"\"", description: "Present when the panel is hidden while kept mounted." },
                DataAttrDoc { name: "data-index", values: "<usize>", description: "Zero-based registration index of the panel." },
                DataAttrDoc { name: "data-starting-style", values: "\"\"", description: "Present on the initial enter frame before settling to idle." },
                DataAttrDoc { name: "data-ending-style", values: "\"\"", description: "Present while exit transitions are active." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "Tab", description: "Moves focus into the active Tabs::Tab or into the active Tabs::Panel." },
        KeyboardDoc { key: "ArrowRight / ArrowLeft", description: "Moves focus between horizontal tabs (RTL-aware)." },
        KeyboardDoc { key: "ArrowDown / ArrowUp", description: "Moves focus between vertical tabs." },
        KeyboardDoc { key: "Home / End", description: "Moves focus to the first or last enabled tab." },
        KeyboardDoc { key: "Space / Enter", description: "Activates the focused tab (required in Manual activation mode)." },
    ],
};
