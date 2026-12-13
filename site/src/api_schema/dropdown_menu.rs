use super::{
    ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc, shared_menu::menu_parts_slice,
};

pub(super) const DROPDOWN_MENU_DOC: ComponentDoc = ComponentDoc {
    slug: "dropdown-menu",
    title: "Dropdown Menu",
    description: "Button-triggered floating menu with roving focus, typeahead search, checkbox and radio item groups, nested submenus, and collision-aware positioning.",
    keywords: "dropdown menu trigger button submenu checkbox radio group typeahead floating",
    anatomy: "use monoxus::DropdownMenu;\n\nrsx! {\n    DropdownMenu::Root {\n        DropdownMenu::Trigger { \"Options\" }\n        DropdownMenu::Portal {\n            DropdownMenu::Content {\n                DropdownMenu::Group {\n                    DropdownMenu::GroupHeading { \"Actions\" }\n                    DropdownMenu::Item { \"Duplicate\" }\n                }\n                DropdownMenu::Separator {}\n                DropdownMenu::CheckboxItem {\n                    DropdownMenu::ItemIndicator { \"✓\" }\n                    \"Pinned\"\n                }\n                DropdownMenu::RadioGroup { default_value: \"list\",\n                    DropdownMenu::RadioItem { value: \"list\",\n                        DropdownMenu::ItemIndicator { \"•\" }\n                        \"List view\"\n                    }\n                }\n                DropdownMenu::Sub {\n                    DropdownMenu::SubTrigger { \"Share\" }\n                    DropdownMenu::Portal {\n                        DropdownMenu::SubContent {\n                            DropdownMenu::Item { \"Copy link\" }\n                        }\n                    }\n                }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-menus/src/dropdown_menu/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/",
    aria_label: "WAI-ARIA Menu Button Pattern",
    parts: menu_parts_slice!(
        "DropdownMenu",
        "dropdown-menu",
        [
            PartDoc {
                name: "DropdownMenuRoot",
                description: "Non-DOM state provider coordinating controlled/uncontrolled open state, modal policy, direction, and lifecycle.",
                props: &[
                    PropDoc { name: "open", type_simple: "bool", type_full: "Option<bool>", default: None, required: false, description: "Controlled open state." },
                    PropDoc { name: "default_open", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Initial open state when uncontrolled." },
                    PropDoc { name: "on_open_change", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Called when open state changes." },
                    PropDoc { name: "on_open_change_details", type_simple: "EventHandler<ChangeEvent<bool>>", type_full: "Option<EventHandler<ChangeEvent<bool>>>", default: None, required: false, description: "Called with full ChangeEvent details (reason, source, cancelation) when open state changes." },
                    PropDoc { name: "on_open_change_complete", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Called after open/close presence transitions complete." },
                    PropDoc { name: "modal", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Enables modal outside-pointer blocking while open." },
                    PropDoc { name: "dismiss_on_window_blur", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Dismisses the open dropdown menu automatically when the host window loses focus." },
                    PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<Direction>", default: None, required: false, description: "Reading direction (Ltr | Rtl) inherited from DirectionProvider when omitted." },
                    PropDoc { name: "loop_focus", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Wraps keyboard arrow navigation from last item to first and vice versa." },
                    PropDoc { name: "submenu_open_delay_ms", type_simple: "u64", type_full: "Option<u64>", default: Some("100"), required: false, description: "Default hover delay in milliseconds before nested submenus open." },
                ],
                data_attrs: &[],
                css_vars: &[],
            },
            PartDoc {
                name: "DropdownMenuTrigger",
                description: "Interactive button toggling the enclosing DropdownMenu and restoring focus on close.",
                props: &[
                    PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables the trigger button." },
                ],
                data_attrs: &[
                    DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current dropdown menu open state." },
                    DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
                    DataAttrDoc { name: "data-monoxus-dropdown-menu-trigger", values: "\"\"", description: "Part marker attribute." },
                ],
                css_vars: &[],
            },
        ]
    ),
    keyboard: &[
        KeyboardDoc { key: "Enter / Space / ArrowDown (Trigger)", description: "Opens the dropdown menu and focuses the first enabled item." },
        KeyboardDoc { key: "ArrowDown / ArrowUp", description: "Moves focus to the next or previous enabled menu item." },
        KeyboardDoc { key: "Home / End", description: "Moves focus to the first or last enabled menu item." },
        KeyboardDoc { key: "Enter / Space (Item)", description: "Activates the highlighted item or opens a highlighted submenu." },
        KeyboardDoc { key: "ArrowRight / ArrowLeft", description: "Opens a highlighted submenu or closes the active submenu back to its SubTrigger (mirrored in RTL)." },
        KeyboardDoc { key: "Printable characters", description: "Typeahead search highlights the next matching enabled item." },
        KeyboardDoc { key: "Escape", description: "Closes the menu and restores focus to DropdownMenuTrigger." },
    ],
};
