use iconoxus::lucide::Search;
use monoxus::Command;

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
            Search {
                "aria-hidden": "true",
            }
            Command::Input {
                placeholder: "Type a command or search...",
            }
        }
        Command::List {
            Command::Viewport {
                Command::Empty {
                    "No results found."
                }
                Command::Group {
                    value: "suggestions",
                    Command::GroupHeading {
                        "Suggestions"
                    }
                    Command::GroupItems {
                        for (label, keywords, shortcut) in SUGGESTIONS {
                            Command::Item {
                                value: label,
                                keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                span {
                                    "{label}"
                                }
                                span {
                                    "{shortcut}"
                                }
                            }
                        }
                    }
                }
                Command::Separator {}
                Command::Group {
                    value: "settings",
                    Command::GroupHeading {
                        "Settings"
                    }
                    Command::GroupItems {
                        for (label, keywords, shortcut) in SETTINGS {
                            Command::Item {
                                value: label,
                                keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                span {
                                    "{label}"
                                }
                                span {
                                    "{shortcut}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}