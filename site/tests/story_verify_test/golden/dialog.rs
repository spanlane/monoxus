use dioxus::prelude::*;
use iconoxus::lucide::{ChevronDown, X};
use monoxus::{Dialog, Menu};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn dialog_codegen_matches_rustc_compiled_golden() {
    // 1. dialog (Default — Hero)
    let default = golden! {
        Dialog {
            Dialog::Trigger {
                "View notifications"
            }
            Dialog::Portal {
                Dialog::Backdrop {}
                Dialog::Viewport {
                    Dialog::Popup {
                        Dialog::Title {
                            "Notifications"
                        }
                        Dialog::Description {
                            "You are all caught up. Good job!"
                        }
                        Dialog::Close {
                            "Close"
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("dialog", &[], false);
    assert!(
        generated.starts_with("use monoxus::Dialog;\n\nrsx! {"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default));

    let configured = golden! {
        Dialog {
            modal: Dialog::Mode::TrapFocus,
            disable_pointer_dismissal: true,
            Dialog::Trigger {
                disabled: true,
                "View notifications"
            }
            Dialog::Portal {
                Dialog::Backdrop {}
                Dialog::Viewport {
                    Dialog::Popup {
                        escape_key_down_behavior: Dialog::DismissBehavior::Ignore,
                        interact_outside_behavior: Dialog::DismissBehavior::DeferOtherwiseClose,
                        Dialog::Title {
                            "Notifications"
                        }
                        Dialog::Description {
                            "You are all caught up. Good job!"
                        }
                        Dialog::Close {
                            disabled: true,
                            "Close"
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls(
        "dialog",
        &[
            ("modal", ControlValue::Choice(String::from("trap-focus"))),
            ("disable_pointer_dismissal", ControlValue::Boolean(true)),
            ("trigger_disabled", ControlValue::Boolean(true)),
            ("close_disabled", ControlValue::Boolean(true)),
            (
                "escape_key_down_behavior",
                ControlValue::Choice(String::from("ignore")),
            ),
            (
                "interact_outside_behavior",
                ControlValue::Choice(String::from("defer-otherwise-close")),
            ),
        ],
        false,
    );
    assert!(
        generated.contains("use monoxus::Dialog;"),
        "{generated}"
    );
    assert!(
        !generated.contains("monoxus::foundation::"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(configured));

    // 2. dialog-nested
    let nested = golden! {
        Dialog {
            Dialog::Trigger {
                "View notifications"
            }
            Dialog::Portal {
                Dialog::Backdrop {}
                Dialog::Viewport {
                    Dialog::Popup {
                        Dialog::Title {
                            "Notifications"
                        }
                        Dialog::Description {
                            "You are all caught up. Good job!"
                        }
                        Dialog {
                            Dialog::Trigger {
                                "Customize"
                            }
                            Dialog::Portal {
                                Dialog::Viewport {
                                    Dialog::Popup {
                                        Dialog::Title {
                                            "Customize notifications"
                                        }
                                        Dialog::Description {
                                            "Review your settings here."
                                        }
                                        Dialog::Close {
                                            "Close"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("dialog-nested", &[], false);
    assert_eq!(body_of(&generated), squash(nested));

    // 3. dialog-focus-management
    let focus_mgmt = golden! {
        div {
            Dialog {
                Dialog::Trigger {
                    "Open feedback"
                }
                Dialog::Portal {
                    Dialog::Backdrop {}
                    Dialog::Viewport {
                        Dialog::Popup {
                            initial_focus: Dialog::OpenFocusPolicy::Target(String::from("dialog-focus-feedback")),
                            final_focus: Dialog::CloseFocusPolicy::Target(String::from("dialog-focus-return")),
                            Dialog::Title {
                                "Feedback form"
                            }
                            Dialog::Description {
                                "Your feedback means a lot to us."
                            }
                            div {
                                div {
                                    label {
                                        r#for: "dialog-focus-name",
                                        "Full name"
                                    }
                                    input {
                                        id: "dialog-focus-name",
                                        placeholder: "Enter your name",
                                    }
                                }
                                div {
                                    label {
                                        r#for: "dialog-focus-feedback",
                                        "Feedback"
                                    }
                                    input {
                                        id: "dialog-focus-feedback",
                                        required: true,
                                        placeholder: "Enter your feedback",
                                    }
                                }
                            }
                            Dialog::Close {
                                "Close"
                            }
                        }
                    }
                }
            }
            button {
                id: "dialog-focus-return",
                r#type: "button",
                "Final focus"
            }
        }
    };
    let generated = render_code_with_controls("dialog-focus-management", &[], false);
    assert_eq!(body_of(&generated), squash(focus_mgmt));

    // 4. dialog-outside-scroll
    let _compiled: fn() -> Element = || {
        const SECTIONS: [(&str, &str); 2] = [("Title", "Body"), ("Next", "More")];
        rsx! {
            Dialog {
                Dialog::Trigger {
                    "Open dialog"
                }
                Dialog::Portal {
                    Dialog::Backdrop {}
                    Dialog::Viewport {
                        div {
                            Dialog::Popup {
                                initial_focus: Dialog::OpenFocusPolicy::Popup,
                                div {
                                    Dialog::Title {
                                        "Dialog"
                                    }
                                    Dialog::Description {
                                        "This layout keeps an outer container scrollable while the dialog can extend past the bottom edge."
                                    }
                                    Dialog::Close {
                                        "aria-label": "Close",
                                        X {
                                            "aria-hidden": "true",
                                        }
                                    }
                                }
                                div {
                                    for (title, body) in SECTIONS {
                                        section {
                                            h3 { "{title}" }
                                            p { "{body}" }
                                        }
                                    }
                                }
                                p {
                                    "Related docs: "
                                    a {
                                        href: "/docs/components/scroll-area",
                                        "Scroll Area"
                                    }
                                    ", "
                                    a {
                                        href: "/docs/components/drawer",
                                        "Drawer"
                                    }
                                    ", "
                                    a {
                                        href: "/docs/components/popover",
                                        "Popover"
                                    }
                                    "."
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let outside_scroll = "Dialog { Dialog::Trigger { \"Open dialog\" } Dialog::Portal { Dialog::Backdrop {} Dialog::Viewport { div { Dialog::Popup { initial_focus: Dialog::OpenFocusPolicy::Popup, div { Dialog::Title { \"Dialog\" } Dialog::Description { \"This layout keeps an outer container scrollable while the dialog can extend past the bottom edge.\" } Dialog::Close { \"aria-label\": \"Close\", X { \"aria-hidden\": \"true\", } } } div { for (title, body) in SECTIONS { section { h3 { \"{title}\" } p { \"{body}\" } } } } p { \"Related docs: \" a { href: \"/docs/components/scroll-area\", \"Scroll Area\" } \", \" a { href: \"/docs/components/drawer\", \"Drawer\" } \", \" a { href: \"/docs/components/popover\", \"Popover\" } \".\" } } } } } }";
    let generated = render_code_with_controls("dialog-outside-scroll", &[], false);
    assert!(generated.contains("use iconoxus::lucide::X;"), "{generated}");
    assert!(generated.contains("const SECTIONS:"), "{generated}");
    assert_eq!(body_of(&generated), squash(outside_scroll));

    // 5. dialog-inside-scroll
    let _compiled: fn() -> Element = || {
        const SECTIONS: [(&str, &str); 2] = [("Title", "Body"), ("Next", "More")];
        rsx! {
            Dialog {
                Dialog::Trigger {
                    "Open dialog"
                }
                Dialog::Portal {
                    Dialog::Backdrop {}
                    Dialog::Viewport {
                        Dialog::Popup {
                            div {
                                Dialog::Title {
                                    "Dialog"
                                }
                                Dialog::Description {
                                    "This layout keeps the popup fully on screen while allowing its content to scroll."
                                }
                            }
                            div {
                                for (title, body) in SECTIONS {
                                    section {
                                        h3 { "{title}" }
                                        p { "{body}" }
                                    }
                                }
                            }
                            div {
                                Dialog::Close {
                                    "Close"
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let inside_scroll = "Dialog { Dialog::Trigger { \"Open dialog\" } Dialog::Portal { Dialog::Backdrop {} Dialog::Viewport { Dialog::Popup { div { Dialog::Title { \"Dialog\" } Dialog::Description { \"This layout keeps the popup fully on screen while allowing its content to scroll.\" } } div { for (title, body) in SECTIONS { section { h3 { \"{title}\" } p { \"{body}\" } } } } div { Dialog::Close { \"Close\" } } } } } }";
    let generated = render_code_with_controls("dialog-inside-scroll", &[], false);
    assert!(generated.contains("const SECTIONS:"), "{generated}");
    assert_eq!(body_of(&generated), squash(inside_scroll));

    // 6. dialog-uncontained
    let uncontained = golden! {
        Dialog {
            Dialog::Trigger {
                "Open dialog"
            }
            Dialog::Portal {
                Dialog::Backdrop {}
                Dialog::Viewport {
                    Dialog::Popup {
                        Dialog::Close {
                            "aria-label": "Close",
                            X {
                                "aria-hidden": "true",
                            }
                        }
                        div {
                            Dialog::Title {
                                "Uncontained dialog"
                            }
                            Dialog::Description {
                                "The close button sits outside the visible panel while staying inside Dialog::Popup's focus scope and dismissal boundary."
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("dialog-uncontained", &[], false);
    assert!(generated.contains("use iconoxus::lucide::X;"), "{generated}");
    assert_eq!(body_of(&generated), squash(uncontained));

    // 7. dialog-detached-triggers
    let _compiled: fn() -> Element = || {
        let handle = Dialog::use_handle::<()>();
        rsx! {
            Dialog::Trigger {
                handle: handle.clone(),
                "View notifications"
            }
            Dialog {
                handle,
                Dialog::Portal {
                    Dialog::Backdrop {}
                    Dialog::Popup {
                        Dialog::Title {
                            "Notifications"
                        }
                        Dialog::Description {
                            "You are all caught up. Good job!"
                        }
                        Dialog::Close {
                            "Close"
                        }
                    }
                }
            }
        }
    };
    let pre_golden = stringify!(
        let handle = Dialog::use_handle::<()>();
    );
    let rsx_golden = stringify!(
        Dialog::Trigger {
            handle: handle.clone(),
            "View notifications"
        }
        Dialog {
            handle: handle,
            Dialog::Portal {
                Dialog::Backdrop {}
                Dialog::Popup {
                    Dialog::Title {
                        "Notifications"
                    }
                    Dialog::Description {
                        "You are all caught up. Good job!"
                    }
                    Dialog::Close {
                        "Close"
                    }
                }
            }
        }
    );
    let generated = render_code_with_controls("dialog-detached-triggers", &[], false);
    assert_eq!(preamble_of(&generated), squash(pre_golden));
    assert_eq!(body_of(&generated), squash(rsx_golden));

    // 8. dialog-controlled-multiple-triggers
    let _compiled: fn() -> Element = || {
        let handle = Dialog::use_handle::<u32>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| None::<String>);
        let active_title = handle
            .payload()
            .map(|payload| format!("Dialog {payload}"))
            .unwrap_or_else(|| String::from("Dialog"));
        rsx! {
            div {
                Dialog::Trigger {
                    id: "dialog-trigger-1",
                    handle: handle.clone(),
                    payload: Dialog::Payload::new_eq(1u32),
                    "Open 1"
                }
                Dialog::Trigger {
                    id: "dialog-trigger-2",
                    handle: handle.clone(),
                    payload: Dialog::Payload::new_eq(2u32),
                    "Open 2"
                }
                Dialog::Trigger {
                    id: "dialog-trigger-3",
                    handle: handle.clone(),
                    payload: Dialog::Payload::new_eq(3u32),
                    "Open 3"
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        trigger_id.set(Some(String::from("dialog-trigger-2")));
                        open.set(true);
                    },
                    "Open programmatically"
                }
            }
            Dialog {
                handle: handle.clone(),
                open: open(),
                trigger_id: trigger_id(),
                on_open_change: move |next_open| {
                    open.set(next_open);
                    trigger_id.set(if next_open {
                        handle.active_trigger_id()
                    } else {
                        None
                    });
                },
                Dialog::Portal {
                    Dialog::Backdrop {}
                    Dialog::Popup {
                        Dialog::Title {
                            "{active_title}"
                        }
                        Dialog::Close {
                            "Close"
                        }
                    }
                }
            }
        }
    };
    let pre_golden = stringify!(
        let handle = Dialog::use_handle::<u32>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| None::<String>);
        let active_title = handle
            .payload()
            .map(|payload| format!("Dialog {payload}"))
            .unwrap_or_else(|| String::from("Dialog"));
    );
    let rsx_golden = stringify!(
        div {
            Dialog::Trigger {
                id: "dialog-trigger-1",
                handle: handle.clone(),
                payload: Dialog::Payload::new_eq(1u32),
                "Open 1"
            }
            Dialog::Trigger {
                id: "dialog-trigger-2",
                handle: handle.clone(),
                payload: Dialog::Payload::new_eq(2u32),
                "Open 2"
            }
            Dialog::Trigger {
                id: "dialog-trigger-3",
                handle: handle.clone(),
                payload: Dialog::Payload::new_eq(3u32),
                "Open 3"
            }
            button {
                r#type: "button",
                onclick: move |_| {
                    trigger_id.set(Some(String::from("dialog-trigger-2")));
                    open.set(true);
                },
                "Open programmatically"
            }
        }
        Dialog {
            handle: handle.clone(),
            open: open(),
            trigger_id: trigger_id(),
            on_open_change: move |next_open| {
                open.set(next_open);
                trigger_id.set(if next_open {
                    handle.active_trigger_id()
                } else {
                    None
                });
            },
            Dialog::Portal {
                Dialog::Backdrop {}
                Dialog::Popup {
                    Dialog::Title {
                        "{active_title}"
                    }
                    Dialog::Close {
                        "Close"
                    }
                }
            }
        }
    );
    let generated =
        render_code_with_controls("dialog-controlled-multiple-triggers", &[], false);
    assert_eq!(preamble_of(&generated), squash(pre_golden));
    assert_eq!(body_of(&generated), squash(rsx_golden));

    // 9. dialog-open-from-menu
    let _compiled: fn() -> Element = || {
        let mut open = use_signal(|| false);
        rsx! {
            Menu {
                Menu::Trigger {
                    span {
                        "Playlist"
                    }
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
                                "Details…"
                            }
                        }
                    }
                }
            }
            Dialog {
                open: open(),
                on_open_change: move |next_open| open.set(next_open),
                Dialog::Portal {
                    Dialog::Backdrop {}
                    Dialog::Popup {
                        Dialog::Title {
                            "Playlist details"
                        }
                        Dialog::Description {
                            "This playlist contains 24 songs and was last updated today."
                        }
                        Dialog::Close {
                            "Close"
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
                span {
                    "Playlist"
                }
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
                            "Details…"
                        }
                    }
                }
            }
        }
        Dialog {
            open: open(),
            on_open_change: move |next_open| open.set(next_open),
            Dialog::Portal {
                Dialog::Backdrop {}
                Dialog::Popup {
                    Dialog::Title {
                        "Playlist details"
                    }
                    Dialog::Description {
                        "This playlist contains 24 songs and was last updated today."
                    }
                    Dialog::Close {
                        "Close"
                    }
                }
            }
        }
    );
    let generated = render_code_with_controls("dialog-open-from-menu", &[], false);
    assert!(
        generated.contains("use monoxus::{Dialog, Menu};"),
        "{generated}"
    );
    assert!(
        generated.contains("use iconoxus::lucide::ChevronDown;"),
        "{generated}"
    );
    assert_eq!(preamble_of(&generated), squash(pre_golden));
    assert_eq!(body_of(&generated), squash(rsx_golden));
}
