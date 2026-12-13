use super::{
    ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc, shared_menu::menu_parts_slice,
};

pub(super) const CONTEXT_MENU_DOC: ComponentDoc = ComponentDoc {
    slug: "context-menu",
    title: "Context Menu",
    description: "Virtual-point context menu opened via right-click or 700ms touch long-press, with nested submenus, checkbox/radio items, typeahead, and floating collision avoidance.",
    keywords: "context menu right click long press submenu checkbox radio typeahead floating",
    anatomy: "use monoxus::ContextMenu;\n\nrsx! {\n    ContextMenu::Root {\n        ContextMenu::Trigger { \"Right-click here\" }\n        ContextMenu::Portal {\n            ContextMenu::Content {\n                ContextMenu::Item { \"Back\" }\n                ContextMenu::Separator {}\n                ContextMenu::CheckboxItem {\n                    ContextMenu::ItemIndicator { \"✓\" }\n                    \"Show Grid\"\n                }\n                ContextMenu::RadioGroup { default_value: \"compact\",\n                    ContextMenu::RadioItem { value: \"compact\",\n                        ContextMenu::ItemIndicator { \"•\" }\n                        \"Compact\"\n                    }\n                }\n                ContextMenu::Sub {\n                    ContextMenu::SubTrigger { \"More Tools\" }\n                    ContextMenu::Portal {\n                        ContextMenu::SubContent {\n                            ContextMenu::Item { \"Inspect\" }\n                        }\n                    }\n                }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-menus/src/context_menu/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/",
    aria_label: "WAI-ARIA Menu Pattern",
    parts: menu_parts_slice!(
        "ContextMenu",
        "context-menu",
        [
            PartDoc {
                name: "ContextMenuRoot",
                description: "Non-DOM state provider coordinating virtual-point context menu open state, modal policy, direction, and lifecycle.",
                props: &[
                    PropDoc { name: "open", type_simple: "bool", type_full: "Option<bool>", default: None, required: false, description: "Controlled open state." },
                    PropDoc { name: "default_open", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Initial open state when uncontrolled." },
                    PropDoc { name: "on_open_change", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Called when open state changes." },
                    PropDoc { name: "on_open_change_details", type_simple: "EventHandler<ChangeEvent<bool>>", type_full: "Option<EventHandler<ChangeEvent<bool>>>", default: None, required: false, description: "Called with full ChangeEvent details (reason, source, cancelation) when open state changes." },
                    PropDoc { name: "on_open_change_complete", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Called after open/close presence transitions complete." },
                    PropDoc { name: "modal", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Enables modal outside-pointer blocking while open." },
                    PropDoc { name: "dismiss_on_window_blur", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Dismisses the open context menu automatically when the host window loses focus." },
                    PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<Direction>", default: None, required: false, description: "Reading direction (Ltr | Rtl) inherited from DirectionProvider when omitted." },
                    PropDoc { name: "loop_focus", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Wraps keyboard arrow navigation from last item to first and vice versa." },
                    PropDoc { name: "submenu_open_delay_ms", type_simple: "u64", type_full: "Option<u64>", default: Some("100"), required: false, description: "Default hover delay in milliseconds before nested submenus open." },
                ],
                data_attrs: &[],
                css_vars: &[],
            },
            PartDoc {
                name: "ContextMenuTrigger",
                description: "Interactive target region capturing right-click `contextmenu` events and 700ms non-mouse long-press gestures.",
                props: &[
                    PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables opening the context menu from this trigger." },
                ],
                data_attrs: &[
                    DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current context menu open state." },
                    DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
                    DataAttrDoc { name: "data-monoxus-context-menu-trigger", values: "\"\"", description: "Part marker attribute." },
                ],
                css_vars: &[],
            },
        ]
    ),
    keyboard: &[
        KeyboardDoc { key: "ArrowDown / ArrowUp", description: "Moves focus to the next or previous enabled menu item." },
        KeyboardDoc { key: "Home / End", description: "Moves focus to the first or last enabled menu item." },
        KeyboardDoc { key: "Enter / Space", description: "Activates the highlighted item or opens a highlighted submenu." },
        KeyboardDoc { key: "ArrowRight / ArrowLeft", description: "Opens a highlighted submenu or closes the active submenu back to its SubTrigger (mirrored in RTL)." },
        KeyboardDoc { key: "Printable characters", description: "Typeahead search highlights the next matching enabled item." },
        KeyboardDoc { key: "Escape", description: "Closes the context menu tree." },
    ],
};
