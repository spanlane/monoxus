use super::{
    ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc, shared_menu::menu_parts_slice,
};

pub(super) const MENUBAR_DOC: ComponentDoc = ComponentDoc {
    slug: "menubar",
    title: "Menubar",
    description: "Desktop-style horizontal menubar coordinating multiple named menus with roving trigger focus, pointer hover-swap, cross-menu arrow navigation, and nested submenus.",
    keywords: "menubar desktop menu bar horizontal hover swap roving focus submenu",
    anatomy: "use monoxus::Menubar;\n\nrsx! {\n    Menubar::Root {\n        Menubar::Menu { value: \"file\",\n            Menubar::Trigger { \"File\" }\n            Menubar::Portal {\n                Menubar::Content {\n                    Menubar::Item { \"New Tab\" }\n                    Menubar::Separator {}\n                    Menubar::Sub {\n                        Menubar::SubTrigger { \"Share\" }\n                        Menubar::Portal {\n                            Menubar::SubContent {\n                                Menubar::Item { \"Email link\" }\n                            }\n                        }\n                    }\n                }\n            }\n        }\n        Menubar::Menu { value: \"view\",\n            Menubar::Trigger { \"View\" }\n            Menubar::Portal {\n                Menubar::Content {\n                    Menubar::CheckboxItem {\n                        Menubar::ItemIndicator { \"✓\" }\n                        \"Always Show Bookmarks\"\n                    }\n                    Menubar::RadioGroup { default_value: \"100\",\n                        Menubar::RadioItem { value: \"100\",\n                            Menubar::ItemIndicator { \"•\" }\n                            \"100% Zoom\"\n                        }\n                    }\n                }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-menus/src/menubar/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/menubar/",
    aria_label: "WAI-ARIA Menubar Pattern",
    parts: menu_parts_slice!(
        "Menubar",
        "menubar",
        [
            PartDoc {
                name: "MenubarRoot",
                description: "Horizontal `role=\"menubar\"` root container coordinating roving focus, hover swaps, and cross-menu keyboard navigation.",
                props: &[
                    PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled active menu value (empty string when all menus are closed)." },
                    PropDoc { name: "default_value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial active menu value when uncontrolled." },
                    PropDoc { name: "on_value_change", type_simple: "EventHandler<String>", type_full: "Option<EventHandler<String>>", default: None, required: false, description: "Called when the active top-level menu value changes." },
                    PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<String>>", type_full: "Option<EventHandler<ChangeEvent<String>>>", default: None, required: false, description: "Called with full ChangeEvent details (reason, source, cancelation) when the active top-level menu value changes." },
                    PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<Direction>", default: None, required: false, description: "Reading direction (Ltr | Rtl) inherited from DirectionProvider when omitted." },
                    PropDoc { name: "loop_focus", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Wraps horizontal trigger and vertical menu keyboard navigation." },
                    PropDoc { name: "dismiss_on_window_blur", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Dismisses the active menubar menu automatically when the host window loses focus." },
                    PropDoc { name: "submenu_open_delay_ms", type_simple: "u64", type_full: "Option<u64>", default: Some("100"), required: false, description: "Default hover delay in milliseconds before nested submenus open." },
                ],
                data_attrs: &[
                    DataAttrDoc { name: "data-monoxus-menubar-root", values: "\"\"", description: "Part marker attribute." },
                ],
                css_vars: &[],
            },
            PartDoc {
                name: "MenubarMenu",
                description: "Non-DOM named menu slot owned by MenubarRoot.",
                props: &[
                    PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Unique menu identifier; auto-generated when omitted." },
                    PropDoc { name: "on_open_change_details", type_simple: "EventHandler<ChangeEvent<bool>>", type_full: "Option<EventHandler<ChangeEvent<bool>>>", default: None, required: false, description: "Called with full ChangeEvent details (reason, source, cancelation) when this menu's open state changes." },
                    PropDoc { name: "on_open_change_complete", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Called after this menu's open/close presence transitions complete." },
                ],
                data_attrs: &[],
                css_vars: &[],
            },
            PartDoc {
                name: "MenubarTrigger",
                description: "Interactive `role=\"menuitem\"` button inside MenubarMenu participating in horizontal roving focus and pointer hover-swap.",
                props: &[
                    PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables this menu trigger and excludes it from roving focus." },
                ],
                data_attrs: &[
                    DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Whether this menu is currently open." },
                    DataAttrDoc { name: "data-highlighted", values: "\"\"", description: "Present when the trigger is focused or active." },
                    DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
                    DataAttrDoc { name: "data-monoxus-menubar-trigger", values: "\"\"", description: "Part marker attribute." },
                ],
                css_vars: &[],
            },
        ]
    ),
    keyboard: &[
        KeyboardDoc { key: "ArrowRight / ArrowLeft (Trigger)", description: "Moves focus to the next or previous menubar trigger (and swaps open menu when active)." },
        KeyboardDoc { key: "Home / End (Trigger)", description: "Moves focus to the first or last enabled menubar trigger." },
        KeyboardDoc { key: "Enter / Space / ArrowDown (Trigger)", description: "Opens the focused menu and moves focus to its first enabled item." },
        KeyboardDoc { key: "ArrowDown / ArrowUp (Content)", description: "Moves focus between enabled items inside the open menu." },
        KeyboardDoc { key: "ArrowRight / ArrowLeft (Content)", description: "Opens/closes submenus or steps across adjacent top-level menubar menus." },
        KeyboardDoc { key: "Printable characters", description: "Typeahead search highlights the next matching item." },
        KeyboardDoc { key: "Escape", description: "Closes the active menu and returns focus to its MenubarTrigger." },
    ],
};
