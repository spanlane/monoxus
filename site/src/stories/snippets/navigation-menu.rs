use iconoxus::lucide::ChevronDown;
use monoxus::NavigationMenu;

const OVERVIEW_LINKS: [(&str, &str); 4] = [
    ("Quick Start", "Install and assemble your first component."),
    ("Accessibility", "Learn how accessible primitives handle focus and semantics."),
    ("Releases", "See what is new in the latest Monoxus versions."),
    ("About", "Learn more about Monoxus and its headless architecture."),
];
const HANDBOOK_LINKS: [(&str, &str); 3] = [
    ("Styling", "Style components with plain CSS, Tailwind CSS, or custom tokens."),
    (
        "Animation",
        "Animate panels with CSS transitions, keyframes, or spring physics.",
    ),
    ("Composition", "Replace and compose parts with your own existing components."),
];

rsx! {
    NavigationMenu {
        NavigationMenu::List {
            NavigationMenu::Item {
                value: "overview",
                NavigationMenu::Trigger {
                    "Overview"
                    NavigationMenu::Icon {
                        ChevronDown {
                            size: 14,
                        }
                    }
                }
                NavigationMenu::Content {
                    ul {
                        for (title, description) in OVERVIEW_LINKS {
                            li {
                                NavigationMenu::Link {
                                    href: "#",
                                    h3 {
                                        "{title}"
                                    }
                                    p {
                                        "{description}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            NavigationMenu::Item {
                value: "handbook",
                NavigationMenu::Trigger {
                    "Handbook"
                    NavigationMenu::Icon {
                        ChevronDown {
                            size: 14,
                        }
                    }
                }
                NavigationMenu::Content {
                    ul {
                        for (title, description) in HANDBOOK_LINKS {
                            li {
                                NavigationMenu::Link {
                                    href: "#",
                                    h3 {
                                        "{title}"
                                    }
                                    p {
                                        "{description}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            NavigationMenu::Item {
                value: "github",
                NavigationMenu::Link {
                    href: "#",
                    "GitHub"
                }
            }
        }
        NavigationMenu::Portal {
            NavigationMenu::Backdrop {}
            NavigationMenu::Positioner {
                side_offset: 10.0,
                collision_avoidance: NavigationMenu::CollisionAvoidance::new(NavigationMenu::CollisionAvoidanceMode::None, NavigationMenu::CollisionAvoidanceMode::Flip, NavigationMenu::FallbackAxisSide::None),
                NavigationMenu::Popup {
                    NavigationMenu::Arrow {}
                    NavigationMenu::Viewport {}
                }
            }
        }
    }
}