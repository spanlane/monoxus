use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const MENUBAR_DOC: ComponentDoc = ComponentDoc {
    slug: "menubar",
    title: "Menubar",
    description: "Desktop-style menu bar container composing Menu trees with horizontal or vertical orientation, roving trigger focus, pointer hover-swap, cross-menu arrow navigation, and nested submenus.",
    keywords: "menubar desktop menu bar horizontal vertical modal hover swap roving focus submenu",
    anatomy: "use monoxus::{Menu, Menubar};\n\nrsx! {\n    Menubar {\n        Menu {\n            Menu::Trigger {}\n            Menu::Portal {\n                Menu::Backdrop {}\n                Menu::Positioner {\n                    Menu::Popup {\n                        Menu::Arrow {}\n                        Menu::Item {}\n                        Menu::LinkItem {}\n                        Menu::Separator {}\n                        Menu::SubmenuRoot {\n                            Menu::SubmenuTrigger {}\n                            Menu::Portal {\n                                Menu::Positioner {\n                                    Menu::Popup {\n                                        Menu::Item {}\n                                    }\n                                }\n                            }\n                        }\n                        Menu::Group {\n                            Menu::GroupLabel {}\n                        }\n                        Menu::RadioGroup {\n                            Menu::RadioItem {\n                                Menu::RadioItemIndicator {}\n                            }\n                        }\n                        Menu::CheckboxItem {\n                            Menu::CheckboxItemIndicator {}\n                        }\n                        Menu::Viewport {}\n                    }\n                }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-menus/src/menubar/mod.rs",
    parts: &[
        PartDoc {
            name: "MenubarRoot",
            description: "Container (`role=\"menubar\"`) coordinating roving focus, modal policy, hover swaps, and cross-menu keyboard navigation across composed Menu trees.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled active menu value (empty string when all menus are closed)." },
                PropDoc { name: "default_value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial active menu value when uncontrolled." },
                PropDoc { name: "on_value_change", type_simple: "EventHandler<String>", type_full: "Option<EventHandler<String>>", default: None, required: false, description: "Called when the active top-level menu value changes." },
                PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<String>>", type_full: "Option<EventHandler<ChangeEvent<String>>>", default: None, required: false, description: "Called with full ChangeEvent details (reason, source, cancelation) when the active top-level menu value changes." },
                PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<Direction>", default: None, required: false, description: "Reading direction (Ltr | Rtl) inherited from MonoxusConfig when omitted." },
                PropDoc { name: "orientation", type_simple: "Menubar::Orientation", type_full: "Menubar::Orientation", default: Some("Menubar::Orientation::Horizontal"), required: false, description: "Layout and roving-focus orientation of the menubar (Horizontal | Vertical)." },
                PropDoc { name: "modal", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Blocks outside pointer interaction while a menu is open while keeping sibling triggers interactive for hover-swap." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables the menubar and all descendant menu triggers." },
                PropDoc { name: "loop_focus", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Wraps trigger and menu item keyboard navigation." },
                PropDoc { name: "dismiss_on_window_blur", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Dismisses the active menubar menu automatically when the host window loses focus." },
                PropDoc { name: "submenu_open_delay_ms", type_simple: "u64", type_full: "Option<u64>", default: Some("100"), required: false, description: "Default hover delay in milliseconds before nested submenus open." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Resolved orientation of the menubar." },
                DataAttrDoc { name: "data-modal", values: "\"\"", description: "Present when modal is true." },
                DataAttrDoc { name: "data-has-submenu-open", values: "\"\"", description: "Present while any menu owned by the menubar is open." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
                DataAttrDoc { name: "data-monoxus-menubar-root", values: "\"\"", description: "Part marker attribute." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "ArrowRight / ArrowLeft (Trigger)", description: "Moves focus to the next or previous menubar trigger (and swaps open menu when active)." },
        KeyboardDoc { key: "Home / End (Trigger)", description: "Moves focus to the first or last enabled menubar trigger." },
        KeyboardDoc { key: "Enter / Space / ArrowDown (Trigger)", description: "Opens the focused menu and moves focus to its first enabled item." },
        KeyboardDoc { key: "ArrowDown / ArrowUp (Content)", description: "Moves focus between enabled items inside the open menu." },
        KeyboardDoc { key: "ArrowRight / ArrowLeft (Content)", description: "Opens/closes submenus or steps across adjacent top-level menubar menus." },
        KeyboardDoc { key: "Printable characters", description: "Typeahead search highlights the next matching item." },
        KeyboardDoc { key: "Escape", description: "Closes the active menu and returns focus to its Menu::Trigger." },
    ],
};
