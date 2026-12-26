use dioxus::prelude::*;
use iconoxus::lucide::Search;
use monoxus::{Button, Command};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn command_stories_codegen_match_rustc_compiled_golden() {
    // 1. command (inline palette)
    let _compiled_command: fn() -> Element = || {
        const SUGGESTIONS: [(&str, &[&str], &str); 3] = [
            ("Calendar", &["schedule", "date", "events"], "G C"),
            ("Search Emoji", &["icons", "symbols", "faces"], "G E"),
            ("Calculator", &["math", "compute", "numbers"], "G M"),
        ];
        const SETTINGS: [(&str, &[&str], &str); 3] = [
            ("Profile", &["account", "user", "avatar"], "⌘ P"),
            ("Billing", &["plan", "invoice", "payment"], "⌘ B"),
            ("Settings", &["preferences", "config", "theme"], "⌘ S"),
        ];
        rsx! {
            Command {
                label: "Command Menu",
                loop_focus: true,
                div {
                    Search { "aria-hidden": "true", }
                    Command::Input {
                        placeholder: "Type a command or search...",
                    }
                }
                Command::List {
                    Command::Viewport {
                        Command::Empty { "No results found." }
                        Command::Group {
                            value: "suggestions",
                            Command::GroupHeading { "Suggestions" }
                            Command::GroupItems {
                                for (label, keywords, shortcut) in SUGGESTIONS {
                                    Command::Item {
                                        value: label,
                                        keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                        span { "{label}" }
                                        span { "{shortcut}" }
                                    }
                                }
                            }
                        }
                        Command::Separator {}
                        Command::Group {
                            value: "settings",
                            Command::GroupHeading { "Settings" }
                            Command::GroupItems {
                                for (label, keywords, shortcut) in SETTINGS {
                                    Command::Item {
                                        value: label,
                                        keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                        span { "{label}" }
                                        span { "{shortcut}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let expected_command = stringify! {
        Command {
            label: "Command Menu",
            loop_focus: true,
            div {
                Search { "aria-hidden": "true", }
                Command::Input {
                    placeholder: "Type a command or search...",
                }
            }
            Command::List {
                Command::Viewport {
                    Command::Empty { "No results found." }
                    Command::Group {
                        value: "suggestions",
                        Command::GroupHeading { "Suggestions" }
                        Command::GroupItems {
                            for (label, keywords, shortcut) in SUGGESTIONS {
                                Command::Item {
                                    value: label,
                                    keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                    span { "{label}" }
                                    span { "{shortcut}" }
                                }
                            }
                        }
                    }
                    Command::Separator {}
                    Command::Group {
                        value: "settings",
                        Command::GroupHeading { "Settings" }
                        Command::GroupItems {
                            for (label, keywords, shortcut) in SETTINGS {
                                Command::Item {
                                    value: label,
                                    keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                    span { "{label}" }
                                    span { "{shortcut}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("command", &[], false);
    assert!(generated.contains("use iconoxus::lucide::Search;"));
    assert!(generated.contains("use monoxus::Command;"));
    assert!(preamble_of(&generated).contains("constSUGGESTIONS:"));
    assert_eq!(body_of(&generated), squash(expected_command));

    let generated_toggled = render_code_with_controls(
        "command",
        &[
            ("vim_bindings", ControlValue::Boolean(false)),
            ("input_disabled", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert!(generated_toggled.contains("vim_bindings: false"));
    assert!(generated_toggled.contains("disabled: true"));

    // 2. command-dialog
    let _compiled_dialog: fn() -> Element = || {
        let mut open = use_signal(|| false);
        const DIALOG_ITEMS: [(&str, &str); 4] = [
            ("Calendar", "G C"),
            ("Search Emoji", "G E"),
            ("Profile", "⌘ P"),
            ("Settings", "⌘ S"),
        ];
        rsx! {
            Button {
                on_click: move |_| open.set(true),
                "Open Command Menu"
            }
            Command::Dialog {
                open: open(),
                on_open_change: move |next| open.set(next),
                loop_focus: true,
                div {
                    Search { "aria-hidden": "true", }
                    Command::Input {
                        placeholder: "Type a command or search...",
                    }
                }
                Command::List {
                    Command::Viewport {
                        Command::Empty { "No results found." }
                        Command::Group {
                            value: "commands",
                            Command::GroupHeading { "Commands" }
                            Command::GroupItems {
                                for (label, shortcut) in DIALOG_ITEMS {
                                    Command::Item {
                                        value: label,
                                        on_select: move |_| open.set(false),
                                        span { "{label}" }
                                        span { "{shortcut}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let expected_dialog = stringify! {
        Button {
            on_click: move |_| open.set(true),
            "Open Command Menu"
        }
        Command::Dialog {
            open: open(),
            on_open_change: move |next| open.set(next),
            loop_focus: true,
            div {
                Search { "aria-hidden": "true", }
                Command::Input {
                    placeholder: "Type a command or search...",
                }
            }
            Command::List {
                Command::Viewport {
                    Command::Empty { "No results found." }
                    Command::Group {
                        value: "commands",
                        Command::GroupHeading { "Commands" }
                        Command::GroupItems {
                            for (label, shortcut) in DIALOG_ITEMS {
                                Command::Item {
                                    value: label,
                                    on_select: move |_| open.set(false),
                                    span { "{label}" }
                                    span { "{shortcut}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated_dialog = render_code_with_controls("command-dialog", &[], false);
    assert!(generated_dialog.contains("use iconoxus::lucide::Search;"));
    assert!(generated_dialog.contains("use monoxus::{Button, Command};"));
    assert!(preamble_of(&generated_dialog).contains("letmutopen=use_signal(||false);"));
    assert_eq!(body_of(&generated_dialog), squash(expected_dialog));
}
