use dioxus::prelude::*;
use iconoxus::lucide::{ChevronDown, ChevronRight, Ellipsis};
use monoxus::{ContextMenu, Menu, Menubar};
use monoxus_site::stories::menu_story::{MenuAnimatingPanel, MenuControlledMultiItems};
use storybooxus::storycore::ControlValue;

use super::{body_of, render_code_with_controls, squash};

#[test]
fn context_menu_codegen_matches_rustc_compiled_golden() {
    // 1. context-menu (Default — Hero)
    let default = golden! {
        ContextMenu {
            ContextMenu::Trigger {
                "Right click here"
            }
            ContextMenu::Portal {
                ContextMenu::Backdrop {}
                ContextMenu::Positioner {
                    ContextMenu::Popup {
                        ContextMenu::Item {
                            "Add to Library"
                        }
                        ContextMenu::Item {
                            "Add to Playlist"
                        }
                        ContextMenu::Separator {}
                        ContextMenu::Item {
                            "Play Next"
                        }
                        ContextMenu::Item {
                            "Play Last"
                        }
                        ContextMenu::Separator {}
                        ContextMenu::Item {
                            "Favorite"
                        }
                        ContextMenu::Item {
                            "Share"
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("context-menu", &[], false);
    assert!(
        generated.starts_with("use monoxus::ContextMenu;\n\nrsx! {"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default));

    let configured = golden! {
        ContextMenu {
            modal: false,
            loop_focus: false,
            highlight_item_on_hover: false,
            disabled: true,
            ContextMenu::Trigger {
                "Right click here"
            }
            ContextMenu::Portal {
                ContextMenu::Backdrop {}
                ContextMenu::Positioner {
                    side: ContextMenu::Side::Top,
                    align: ContextMenu::Align::End,
                    side_offset: 12.0,
                    align_offset: 4.0,
                    ContextMenu::Popup {
                        ContextMenu::Item {
                            close_on_click: false,
                            "Add to Library"
                        }
                        ContextMenu::Item {
                            close_on_click: false,
                            "Add to Playlist"
                        }
                        ContextMenu::Separator {}
                        ContextMenu::Item {
                            close_on_click: false,
                            "Play Next"
                        }
                        ContextMenu::Item {
                            close_on_click: false,
                            "Play Last"
                        }
                        ContextMenu::Separator {}
                        ContextMenu::Item {
                            close_on_click: false,
                            "Favorite"
                        }
                        ContextMenu::Item {
                            close_on_click: false,
                            "Share"
                        }
                    }
                }
            }
        }
    };
    let generated_configured = render_code_with_controls(
        "context-menu",
        &[
            ("modal", ControlValue::Boolean(false)),
            ("loop_focus", ControlValue::Boolean(false)),
            ("highlight_item_on_hover", ControlValue::Boolean(false)),
            ("disabled", ControlValue::Boolean(true)),
            ("side", ControlValue::Choice(String::from("top"))),
            ("align", ControlValue::Choice(String::from("end"))),
            ("side_offset", ControlValue::Float(12.0)),
            ("align_offset", ControlValue::Float(4.0)),
            ("close_on_click", ControlValue::Boolean(false)),
        ],
        false,
    );
    assert_eq!(body_of(&generated_configured), squash(configured));

    // 2. context-menu-submenu (Nested menu)
    let submenu = golden! {
        ContextMenu {
            ContextMenu::Trigger {
                "Right click here"
            }
            ContextMenu::Portal {
                ContextMenu::Positioner {
                    ContextMenu::Popup {
                        ContextMenu::Item {
                            "Add to Library"
                        }
                        ContextMenu::SubmenuRoot {
                            ContextMenu::SubmenuTrigger {
                                "Add to Playlist"
                                ChevronRight {
                                    "aria-hidden": "true",
                                }
                            }
                            ContextMenu::Portal {
                                ContextMenu::Positioner {
                                    align_offset: -4.0,
                                    side_offset: -4.0,
                                    ContextMenu::Popup {
                                        ContextMenu::Item {
                                            "Get Up!"
                                        }
                                        ContextMenu::Item {
                                            "Inside Out"
                                        }
                                        ContextMenu::Item {
                                            "Night Beats"
                                        }
                                        ContextMenu::Separator {}
                                        ContextMenu::Item {
                                            "New playlist…"
                                        }
                                    }
                                }
                            }
                        }
                        ContextMenu::Separator {}
                        ContextMenu::Item {
                            "Play Next"
                        }
                        ContextMenu::Item {
                            "Play Last"
                        }
                        ContextMenu::Separator {}
                        ContextMenu::Item {
                            "Favorite"
                        }
                        ContextMenu::Item {
                            "Share"
                        }
                    }
                }
            }
        }
    };
    let generated_submenu = render_code_with_controls("context-menu-submenu", &[], false);
    assert!(
        generated_submenu.starts_with(
            "use iconoxus::lucide::ChevronRight;\nuse monoxus::ContextMenu;\n\nrsx! {"
        ),
        "{generated_submenu}"
    );
    assert_eq!(body_of(&generated_submenu), squash(submenu));
}

#[test]
fn menubar_codegen_matches_rustc_compiled_golden() {
    let default = golden! {
        Menubar {
            Menu {
                Menu::Trigger {
                    "File"
                }
                Menu::Portal {
                    Menu::Positioner {
                        side_offset: 4.0,
                        Menu::Popup {
                            Menu::Item {
                                "New"
                            }
                            Menu::Item {
                                "Open"
                            }
                            Menu::Item {
                                "Save"
                            }
                            Menu::SubmenuRoot {
                                Menu::SubmenuTrigger {
                                    "Export"
                                    ChevronRight {
                                        "aria-hidden": "true",
                                    }
                                }
                                Menu::Portal {
                                    Menu::Positioner {
                                        side_offset: -4.0,
                                        align_offset: -4.0,
                                        Menu::Popup {
                                            Menu::Item {
                                                "PDF"
                                            }
                                            Menu::Item {
                                                "PNG"
                                            }
                                            Menu::Item {
                                                "SVG"
                                            }
                                        }
                                    }
                                }
                            }
                            Menu::Separator {}
                            Menu::Item {
                                "Print"
                            }
                        }
                    }
                }
            }
            Menu {
                Menu::Trigger {
                    "Edit"
                }
                Menu::Portal {
                    Menu::Positioner {
                        side_offset: 4.0,
                        Menu::Popup {
                            Menu::Item {
                                "Cut"
                            }
                            Menu::Item {
                                "Copy"
                            }
                            Menu::Item {
                                "Paste"
                            }
                        }
                    }
                }
            }
            Menu {
                Menu::Trigger {
                    "View"
                }
                Menu::Portal {
                    Menu::Positioner {
                        side_offset: 4.0,
                        Menu::Popup {
                            Menu::Item {
                                "Zoom In"
                            }
                            Menu::Item {
                                "Zoom Out"
                            }
                            Menu::SubmenuRoot {
                                Menu::SubmenuTrigger {
                                    "Layout"
                                    ChevronRight {
                                        "aria-hidden": "true",
                                    }
                                }
                                Menu::Portal {
                                    Menu::Positioner {
                                        side_offset: -4.0,
                                        align_offset: -4.0,
                                        Menu::Popup {
                                            Menu::Item {
                                                "Single Page"
                                            }
                                            Menu::Item {
                                                "Two Pages"
                                            }
                                            Menu::Item {
                                                "Continuous"
                                            }
                                        }
                                    }
                                }
                            }
                            Menu::Separator {}
                            Menu::Item {
                                "Full Screen"
                            }
                        }
                    }
                }
            }
            Menu {
                disabled: true,
                Menu::Trigger {
                    "Help"
                }
            }
        }
    };
    let generated = render_code_with_controls("menubar", &[], false);
    assert!(
        generated.starts_with(
            "use iconoxus::lucide::ChevronRight;\nuse monoxus::{Menu, Menubar};\n\nrsx! {"
        ),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default));

    let customized = golden! {
        Menubar {
            orientation: Menubar::Orientation::Vertical,
            loop_focus: false,
            modal: false,
            disabled: true,
            dismiss_on_window_blur: true,
            Menu {
                Menu::Trigger {
                    "File"
                }
                Menu::Portal {
                    Menu::Positioner {
                        side_offset: 4.0,
                        Menu::Popup {
                            Menu::Item {
                                "New"
                            }
                            Menu::Item {
                                "Open"
                            }
                            Menu::Item {
                                "Save"
                            }
                            Menu::SubmenuRoot {
                                Menu::SubmenuTrigger {
                                    "Export"
                                    ChevronRight {
                                        "aria-hidden": "true",
                                    }
                                }
                                Menu::Portal {
                                    Menu::Positioner {
                                        side_offset: -4.0,
                                        align_offset: -4.0,
                                        Menu::Popup {
                                            Menu::Item {
                                                "PDF"
                                            }
                                            Menu::Item {
                                                "PNG"
                                            }
                                            Menu::Item {
                                                "SVG"
                                            }
                                        }
                                    }
                                }
                            }
                            Menu::Separator {}
                            Menu::Item {
                                "Print"
                            }
                        }
                    }
                }
            }
            Menu {
                Menu::Trigger {
                    "Edit"
                }
                Menu::Portal {
                    Menu::Positioner {
                        side_offset: 4.0,
                        Menu::Popup {
                            Menu::Item {
                                "Cut"
                            }
                            Menu::Item {
                                "Copy"
                            }
                            Menu::Item {
                                "Paste"
                            }
                        }
                    }
                }
            }
            Menu {
                Menu::Trigger {
                    "View"
                }
                Menu::Portal {
                    Menu::Positioner {
                        side_offset: 4.0,
                        Menu::Popup {
                            Menu::Item {
                                "Zoom In"
                            }
                            Menu::Item {
                                "Zoom Out"
                            }
                            Menu::SubmenuRoot {
                                Menu::SubmenuTrigger {
                                    "Layout"
                                    ChevronRight {
                                        "aria-hidden": "true",
                                    }
                                }
                                Menu::Portal {
                                    Menu::Positioner {
                                        side_offset: -4.0,
                                        align_offset: -4.0,
                                        Menu::Popup {
                                            Menu::Item {
                                                "Single Page"
                                            }
                                            Menu::Item {
                                                "Two Pages"
                                            }
                                            Menu::Item {
                                                "Continuous"
                                            }
                                        }
                                    }
                                }
                            }
                            Menu::Separator {}
                            Menu::Item {
                                "Full Screen"
                            }
                        }
                    }
                }
            }
            Menu {
                Menu::Trigger {
                    "Help"
                }
            }
        }
    };
    let generated_custom = render_code_with_controls(
        "menubar",
        &[
            ("orientation", ControlValue::Choice(String::from("vertical"))),
            ("loop_focus", ControlValue::Boolean(false)),
            ("modal", ControlValue::Boolean(false)),
            ("disabled", ControlValue::Boolean(true)),
            ("help_disabled", ControlValue::Boolean(false)),
            ("dismiss_on_window_blur", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert_eq!(body_of(&generated_custom), squash(customized));
}

#[test]
fn menu_codegen_matches_rustc_compiled_golden() {
    // 1. menu (Default — Hero)
    let default = golden! {
        Menu {
            Menu::Trigger {
                "Song"
                ChevronDown {
                    "aria-hidden": "true",
                }
            }
            Menu::Portal {
                Menu::Backdrop {}
                Menu::Positioner {
                    align: Menu::Align::Start,
                    side_offset: 8.0,
                    Menu::Popup {
                        Menu::Item {
                            "Add to Library"
                        }
                        Menu::Item {
                            "Add to Playlist"
                        }
                        Menu::Separator {}
                        Menu::Item {
                            "Play Next"
                        }
                        Menu::Item {
                            "Play Last"
                        }
                        Menu::Separator {}
                        Menu::Item {
                            "Favorite"
                        }
                        Menu::Item {
                            "Share"
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("menu", &[], false);
    assert!(
        generated.starts_with("use iconoxus::lucide::ChevronDown;\nuse monoxus::Menu;\n\nrsx! {"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default));

    let configured = golden! {
        Menu {
            modal: false,
            loop_focus: false,
            highlight_item_on_hover: false,
            disabled: true,
            Menu::Trigger {
                "Song"
                ChevronDown {
                    "aria-hidden": "true",
                }
            }
            Menu::Portal {
                Menu::Backdrop {}
                Menu::Positioner {
                    side: Menu::Side::Top,
                    align: Menu::Align::End,
                    side_offset: 12.0,
                    align_offset: 4.0,
                    Menu::Popup {
                        Menu::Item {
                            close_on_click: false,
                            "Add to Library"
                        }
                        Menu::Item {
                            close_on_click: false,
                            "Add to Playlist"
                        }
                        Menu::Separator {}
                        Menu::Item {
                            close_on_click: false,
                            "Play Next"
                        }
                        Menu::Item {
                            close_on_click: false,
                            "Play Last"
                        }
                        Menu::Separator {}
                        Menu::Item {
                            close_on_click: false,
                            "Favorite"
                        }
                        Menu::Item {
                            close_on_click: false,
                            "Share"
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls(
        "menu",
        &[
            ("modal", ControlValue::Boolean(false)),
            ("loop_focus", ControlValue::Boolean(false)),
            ("highlight_item_on_hover", ControlValue::Boolean(false)),
            ("disabled", ControlValue::Boolean(true)),
            ("side", ControlValue::Choice(String::from("top"))),
            ("align", ControlValue::Choice(String::from("end"))),
            ("side_offset", ControlValue::Float(12.0)),
            ("align_offset", ControlValue::Float(4.0)),
            ("close_on_click", ControlValue::Boolean(false)),
        ],
        false,
    );
    assert_eq!(body_of(&generated), squash(configured));

    // 2..10: verify every Menu variant renders non-empty headless codegen cleanly
    for slug in [
        "menu-open-on-hover",
        "menu-checkbox-items",
        "menu-radio-items",
        "menu-group-labels",
        "menu-nested",
        "menu-detached-triggers",
        "menu-controlled-multiple-triggers",
        "menu-arrow",
        "menu-animating",
    ] {
        let code = render_code_with_controls(slug, &[], false);
        assert!(code.contains("use monoxus::Menu;"), "{slug}: {code}");
        assert!(code.contains("rsx! {"), "{slug}: {code}");
    }

    // Verify helper components compile in golden! context
    let _multi_helper = golden! {
        MenuControlledMultiItems {}
    };
    let _anim_helper = golden! {
        MenuAnimatingPanel {}
    };
    let _ellipsis_icon = golden! {
        Ellipsis {
            "aria-hidden": "true",
        }
    };
}
