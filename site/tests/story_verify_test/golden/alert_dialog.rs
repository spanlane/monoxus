use dioxus::prelude::*;
use iconoxus::lucide::ChevronDown;
use monoxus::{AlertDialog, Menu};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn alert_dialog_codegen_matches_rustc_compiled_golden() {
    // 1. alert-dialog (Default — Hero)
    let default = golden! {
        AlertDialog {
            AlertDialog::Trigger {
                "Discard draft"
            }
            AlertDialog::Portal {
                AlertDialog::Backdrop {}
                AlertDialog::Viewport {
                    AlertDialog::Popup {
                        AlertDialog::Title {
                            "Discard draft?"
                        }
                        AlertDialog::Description {
                            "You can't undo this action."
                        }
                        AlertDialog::Close {
                            "Cancel"
                        }
                        AlertDialog::Close {
                            "Discard"
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("alert-dialog", &[], false);
    assert!(
        generated.starts_with("use monoxus::AlertDialog;\n\nrsx! {"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default));

    let configured = golden! {
        AlertDialog {
            AlertDialog::Trigger {
                disabled: true,
                "Discard draft"
            }
            AlertDialog::Portal {
                AlertDialog::Backdrop {}
                AlertDialog::Viewport {
                    AlertDialog::Popup {
                        escape_key_down_behavior: AlertDialog::DismissBehavior::Ignore,
                        AlertDialog::Title {
                            "Discard draft?"
                        }
                        AlertDialog::Description {
                            "You can't undo this action."
                        }
                        AlertDialog::Close {
                            disabled: true,
                            "Cancel"
                        }
                        AlertDialog::Close {
                            disabled: true,
                            "Discard"
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls(
        "alert-dialog",
        &[
            ("trigger_disabled", ControlValue::Boolean(true)),
            ("close_disabled", ControlValue::Boolean(true)),
            (
                "escape_key_down_behavior",
                ControlValue::Choice(String::from("ignore")),
            ),
        ],
        false,
    );
    assert!(
        generated.contains("use monoxus::AlertDialog;"),
        "{generated}"
    );
    assert!(
        !generated.contains("monoxus::foundation::"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(configured));

    // 2. alert-dialog-detached-triggers
    let _compiled: fn() -> Element = || {
        let handle = AlertDialog::use_handle::<()>();
        rsx! {
            AlertDialog::Trigger {
                handle: handle.clone(),
                "Discard draft"
            }
            AlertDialog {
                handle: handle.clone(),
                AlertDialog::Portal {
                    AlertDialog::Backdrop {}
                    AlertDialog::Viewport {
                        AlertDialog::Popup {
                            AlertDialog::Title {
                                "Discard draft?"
                            }
                            AlertDialog::Description {
                                "This action cannot be undone."
                            }
                            AlertDialog::Close {
                                "Cancel"
                            }
                            AlertDialog::Close {
                                "Discard"
                            }
                        }
                    }
                }
            }
        }
    };
    let pre_golden = stringify!(
        let handle = AlertDialog::use_handle::<()>();
    );
    let rsx_golden = stringify!(
        AlertDialog::Trigger {
            handle: handle.clone(),
            "Discard draft"
        }
        AlertDialog {
            handle: handle.clone(),
            AlertDialog::Portal {
                AlertDialog::Backdrop {}
                AlertDialog::Viewport {
                    AlertDialog::Popup {
                        AlertDialog::Title {
                            "Discard draft?"
                        }
                        AlertDialog::Description {
                            "This action cannot be undone."
                        }
                        AlertDialog::Close {
                            "Cancel"
                        }
                        AlertDialog::Close {
                            "Discard"
                        }
                    }
                }
            }
        }
    );
    let generated = render_code_with_controls("alert-dialog-detached-triggers", &[], false);
    assert_eq!(preamble_of(&generated), squash(pre_golden));
    assert_eq!(body_of(&generated), squash(rsx_golden));

    // 3. alert-dialog-controlled-multiple-triggers
    let _compiled: fn() -> Element = || {
        let handle = AlertDialog::use_handle::<String>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| Option::<String>::None);
        let active_message = handle
            .payload()
            .unwrap_or_else(|| String::from("Are you sure?"));
        rsx! {
            div {
                AlertDialog::Trigger {
                    id: "alert-trigger-1",
                    handle: handle.clone(),
                    payload: AlertDialog::Payload::new_eq(String::from("Discard draft?")),
                    "Discard"
                }
                AlertDialog::Trigger {
                    id: "alert-trigger-2",
                    handle: handle.clone(),
                    payload: AlertDialog::Payload::new_eq(String::from("Delete project?")),
                    "Delete"
                }
                AlertDialog::Trigger {
                    id: "alert-trigger-3",
                    handle: handle.clone(),
                    payload: AlertDialog::Payload::new_eq(String::from("Sign out?")),
                    "Sign out"
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        trigger_id.set(Some(String::from("alert-trigger-2")));
                        open.set(true);
                    },
                    "Open programmatically"
                }
            }
            AlertDialog {
                handle: handle.clone(),
                open: open(),
                trigger_id: trigger_id(),
                on_open_change: move |next_open: bool| {
                    open.set(next_open);
                    trigger_id.set(if next_open {
                        handle.active_trigger_id()
                    } else {
                        None
                    });
                },
                AlertDialog::Portal {
                    AlertDialog::Backdrop {}
                    AlertDialog::Viewport {
                        AlertDialog::Popup {
                            AlertDialog::Title {
                                "{active_message}"
                            }
                            AlertDialog::Description {
                                "This action cannot be undone."
                            }
                            AlertDialog::Close {
                                "Cancel"
                            }
                            AlertDialog::Close {
                                "Confirm"
                            }
                        }
                    }
                }
            }
        }
    };
    let pre_golden = stringify!(
        let handle = AlertDialog::use_handle::<String>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| Option::<String>::None);
        let active_message = handle
            .payload()
            .unwrap_or_else(|| String::from("Are you sure?"));
    );
    let rsx_golden = stringify!(
        div {
            AlertDialog::Trigger {
                id: "alert-trigger-1",
                handle: handle.clone(),
                payload: AlertDialog::Payload::new_eq(String::from("Discard draft?")),
                "Discard"
            }
            AlertDialog::Trigger {
                id: "alert-trigger-2",
                handle: handle.clone(),
                payload: AlertDialog::Payload::new_eq(String::from("Delete project?")),
                "Delete"
            }
            AlertDialog::Trigger {
                id: "alert-trigger-3",
                handle: handle.clone(),
                payload: AlertDialog::Payload::new_eq(String::from("Sign out?")),
                "Sign out"
            }
            button {
                r#type: "button",
                onclick: move |_| {
                    trigger_id.set(Some(String::from("alert-trigger-2")));
                    open.set(true);
                },
                "Open programmatically"
            }
        }
        AlertDialog {
            handle: handle.clone(),
            open: open(),
            trigger_id: trigger_id(),
            on_open_change: move |next_open: bool| {
                open.set(next_open);
                trigger_id.set(if next_open {
                    handle.active_trigger_id()
                } else {
                    None
                });
            },
            AlertDialog::Portal {
                AlertDialog::Backdrop {}
                AlertDialog::Viewport {
                    AlertDialog::Popup {
                        AlertDialog::Title {
                            "{active_message}"
                        }
                        AlertDialog::Description {
                            "This action cannot be undone."
                        }
                        AlertDialog::Close {
                            "Cancel"
                        }
                        AlertDialog::Close {
                            "Confirm"
                        }
                    }
                }
            }
        }
    );
    let generated =
        render_code_with_controls("alert-dialog-controlled-multiple-triggers", &[], false);
    assert_eq!(preamble_of(&generated), squash(pre_golden));
    assert_eq!(body_of(&generated), squash(rsx_golden));

    // 4. alert-dialog-open-from-menu
    let _compiled: fn() -> Element = || {
        let mut open = use_signal(|| false);
        rsx! {
            Menu {
                Menu::Trigger {
                    "Playlist"
                    ChevronDown {
                        "aria-hidden": "true",
                    }
                }
                Menu::Portal {
                    Menu::Positioner {
                        side_offset: 8.0,
                        align: Menu::Align::Start,
                        Menu::Popup {
                            Menu::Item {
                                "Play"
                            }
                            Menu::Item {
                                "Share"
                            }
                            Menu::Separator {}
                            Menu::Item {
                                on_select: move |_| open.set(true),
                                "Delete…"
                            }
                        }
                    }
                }
            }
            AlertDialog {
                open: open(),
                on_open_change: move |next_open: bool| open.set(next_open),
                AlertDialog::Portal {
                    AlertDialog::Backdrop {}
                    AlertDialog::Viewport {
                        AlertDialog::Popup {
                            AlertDialog::Title {
                                "Delete playlist?"
                            }
                            AlertDialog::Description {
                                "You can't undo this action."
                            }
                            AlertDialog::Close {
                                "Cancel"
                            }
                            AlertDialog::Close {
                                "Delete"
                            }
                        }
                    }
                }
            }
        }
    };
    let pre_golden = stringify!(
        let mut open = use_signal(|| false);
    );
    let rsx_golden = stringify!(
        Menu {
            Menu::Trigger {
                "Playlist"
                ChevronDown {
                    "aria-hidden": "true",
                }
            }
            Menu::Portal {
                Menu::Positioner {
                    side_offset: 8.0,
                    align: Menu::Align::Start,
                    Menu::Popup {
                        Menu::Item {
                            "Play"
                        }
                        Menu::Item {
                            "Share"
                        }
                        Menu::Separator {}
                        Menu::Item {
                            on_select: move |_| open.set(true),
                            "Delete…"
                        }
                    }
                }
            }
        }
        AlertDialog {
            open: open(),
            on_open_change: move |next_open: bool| open.set(next_open),
            AlertDialog::Portal {
                AlertDialog::Backdrop {}
                AlertDialog::Viewport {
                    AlertDialog::Popup {
                        AlertDialog::Title {
                            "Delete playlist?"
                        }
                        AlertDialog::Description {
                            "You can't undo this action."
                        }
                        AlertDialog::Close {
                            "Cancel"
                        }
                        AlertDialog::Close {
                            "Delete"
                        }
                    }
                }
            }
        }
    );
    let generated = render_code_with_controls("alert-dialog-open-from-menu", &[], false);
    assert!(
        generated.contains("use monoxus::{AlertDialog, Menu};"),
        "{generated}"
    );
    assert!(
        generated.contains("use iconoxus::lucide::ChevronDown;"),
        "{generated}"
    );
    assert_eq!(preamble_of(&generated), squash(pre_golden));
    assert_eq!(body_of(&generated), squash(rsx_golden));
}
