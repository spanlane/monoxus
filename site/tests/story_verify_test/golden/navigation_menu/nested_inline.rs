use dioxus::prelude::*;
use iconoxus::lucide::ChevronDown;
use monoxus::NavigationMenu;

use super::super::{body_of, preamble_of, render_code_with_controls, squash};

#[allow(clippy::type_complexity)]
pub(super) fn verify_nested_inline() {
    // 3. navigation-menu-nested-inline
    let (pre_inline, rsx_inline) = {
        const AUDIENCE_MENUS: [(&str, &str, &str, &str, &str, &[(&str, &str)]); 4] = [
            (
                "developers",
                "Developers",
                "Go from idea to UI faster.",
                "Build product UI without giving up control",
                "Start with accessible parts and shape them to your app instead of working around a preset design system.",
                &[
                    (
                        "Quick start",
                        "Install Monoxus and get your first interactive primitive on screen fast.",
                    ),
                    (
                        "Composition",
                        "Wrap and combine parts to match your product structure without hacks.",
                    ),
                ],
            ),
            (
                "systems",
                "Design Systems",
                "Keep patterns aligned across teams.",
                "Turn shared standards into working components",
                "Connect tokens, states, and accessibility rules once, then give every product team the same solid starting point.",
                &[
                    (
                        "Styling",
                        "Map tokens and component states to your own CSS or utility setup.",
                    ),
                    (
                        "Accessibility",
                        "Review keyboard support and semantic defaults before anything ships.",
                    ),
                    (
                        "Tooltip",
                        "Set one clear pattern for lightweight help, hints, and field guidance.",
                    ),
                    (
                        "Popover",
                        "Handle richer anchored panels like menus, inspectors, and onboarding.",
                    ),
                ],
            ),
            (
                "managers",
                "Engineering Leads",
                "Roll out shared UI without drag.",
                "Give squads clear defaults and room to move",
                "Use the docs to align on quality bars, upgrades, and extension points while still leaving teams space to customize.",
                &[
                    (
                        "Releases",
                        "Track version changes and migration notes before upgrades surprise teams.",
                    ),
                    (
                        "Type safety",
                        "See how the primitives type custom wrappers and shared abstractions.",
                    ),
                    (
                        "Forms",
                        "Standardize validation and field patterns teams reach for constantly.",
                    ),
                ],
            ),
            (
                "startups",
                "Startups",
                "Ship polished basics while things change.",
                "Get sturdy UI foundations in place early",
                "Cover the hard interaction details now so your team can spend more time on the product ideas that actually differentiate you.",
                &[
                    (
                        "Quick start",
                        "Get the crate installed and your first component working in minutes.",
                    ),
                    (
                        "Menu",
                        "Add action menus with keyboard support and focus handling already done.",
                    ),
                    (
                        "Dialog",
                        "Launch settings or upgrade flows without rebuilding focus management.",
                    ),
                ],
            ),
        ];
        const GUIDE_LINKS: [(&str, &str); 3] = [
            (
                "Accessibility handbook",
                "Take a practical pass over focus order, semantics, and keyboard support.",
            ),
            (
                "Composition handbook",
                "Learn when to wrap parts, share behavior, and expose flexible APIs.",
            ),
            (
                "Styling handbook",
                "Apply tokens and state styles without fighting the underlying markup.",
            ),
        ];
        let _compiled: fn() -> Element = || {
            rsx! {
                NavigationMenu {
                    NavigationMenu::List {
                        NavigationMenu::Item {
                            value: "product",
                            NavigationMenu::Trigger {
                                "Product"
                                NavigationMenu::Icon {
                                    ChevronDown {
                                        size: 14,
                                    }
                                }
                            }
                            NavigationMenu::Content {
                                NavigationMenu {
                                    orientation: NavigationMenu::Orientation::Vertical,
                                    default_value: "developers",
                                    div {
                                        NavigationMenu::List {
                                            for (value, label, hint, title, description, links) in AUDIENCE_MENUS {
                                                NavigationMenu::Item {
                                                    value: value,
                                                    NavigationMenu::Trigger {
                                                        span {
                                                            "{label}"
                                                        }
                                                        span {
                                                            "{hint}"
                                                        }
                                                    }
                                                    NavigationMenu::Content {
                                                        div {
                                                            h4 {
                                                                "{title}"
                                                            }
                                                            p {
                                                                "{description}"
                                                            }
                                                        }
                                                        ul {
                                                            for (link_title, link_description) in links.iter().copied() {
                                                                li {
                                                                    NavigationMenu::Link {
                                                                        href: "#",
                                                                        h5 {
                                                                            "{link_title}"
                                                                        }
                                                                        p {
                                                                            "{link_description}"
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        NavigationMenu::Viewport {}
                                    }
                                }
                            }
                        }
                        NavigationMenu::Item {
                            value: "learn",
                            NavigationMenu::Trigger {
                                "Learn"
                                NavigationMenu::Icon {
                                    ChevronDown {
                                        size: 14,
                                    }
                                }
                            }
                            NavigationMenu::Content {
                                div {
                                    div {
                                        h4 {
                                            "Where teams usually start"
                                        }
                                        p {
                                            "These are the docs people reach for first when they are turning a prototype into shared UI."
                                        }
                                    }
                                    ul {
                                        for (title, description) in GUIDE_LINKS {
                                            li {
                                                NavigationMenu::Link {
                                                    href: "#",
                                                    h5 {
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
                        }
                        NavigationMenu::Item {
                            value: "releases",
                            NavigationMenu::Link {
                                href: "#",
                                "Releases"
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
        };
        (
            stringify!(
                const AUDIENCE_MENUS: [(&str, &str, &str, &str, &str, &[(&str, &str)]); 4] = [
                    (
                        "developers",
                        "Developers",
                        "Go from idea to UI faster.",
                        "Build product UI without giving up control",
                        "Start with accessible parts and shape them to your app instead of working around a preset design system.",
                        &[
                            ("Quick start", "Install Monoxus and get your first interactive primitive on screen fast.",),
                            ("Composition", "Wrap and combine parts to match your product structure without hacks.",),
                        ],
                    ),
                    (
                        "systems",
                        "Design Systems",
                        "Keep patterns aligned across teams.",
                        "Turn shared standards into working components",
                        "Connect tokens, states, and accessibility rules once, then give every product team the same solid starting point.",
                        &[
                            ("Styling", "Map tokens and component states to your own CSS or utility setup.",),
                            ("Accessibility", "Review keyboard support and semantic defaults before anything ships.",),
                            ("Tooltip", "Set one clear pattern for lightweight help, hints, and field guidance.",),
                            ("Popover", "Handle richer anchored panels like menus, inspectors, and onboarding.",),
                        ],
                    ),
                    (
                        "managers",
                        "Engineering Leads",
                        "Roll out shared UI without drag.",
                        "Give squads clear defaults and room to move",
                        "Use the docs to align on quality bars, upgrades, and extension points while still leaving teams space to customize.",
                        &[
                            ("Releases", "Track version changes and migration notes before upgrades surprise teams.",),
                            ("Type safety", "See how the primitives type custom wrappers and shared abstractions.",),
                            ("Forms", "Standardize validation and field patterns teams reach for constantly.",),
                        ],
                    ),
                    (
                        "startups",
                        "Startups",
                        "Ship polished basics while things change.",
                        "Get sturdy UI foundations in place early",
                        "Cover the hard interaction details now so your team can spend more time on the product ideas that actually differentiate you.",
                        &[
                            ("Quick start", "Get the crate installed and your first component working in minutes.",),
                            ("Menu", "Add action menus with keyboard support and focus handling already done.",),
                            ("Dialog", "Launch settings or upgrade flows without rebuilding focus management.",),
                        ],
                    ),
                ];
                const GUIDE_LINKS: [(&str, &str); 3] = [
                    ("Accessibility handbook", "Take a practical pass over focus order, semantics, and keyboard support.",),
                    ("Composition handbook", "Learn when to wrap parts, share behavior, and expose flexible APIs.",),
                    ("Styling handbook", "Apply tokens and state styles without fighting the underlying markup.",),
                ];
            ),
            stringify!(
                NavigationMenu {
                    NavigationMenu::List {
                        NavigationMenu::Item {
                            value: "product",
                            NavigationMenu::Trigger {
                                "Product"
                                NavigationMenu::Icon {
                                    ChevronDown {
                                        size: 14,
                                    }
                                }
                            }
                            NavigationMenu::Content {
                                NavigationMenu {
                                    orientation: NavigationMenu::Orientation::Vertical,
                                    default_value: "developers",
                                    div {
                                        NavigationMenu::List {
                                            for (value, label, hint, title, description, links) in AUDIENCE_MENUS {
                                                NavigationMenu::Item {
                                                    value: value,
                                                    NavigationMenu::Trigger {
                                                        span {
                                                            "{label}"
                                                        }
                                                        span {
                                                            "{hint}"
                                                        }
                                                    }
                                                    NavigationMenu::Content {
                                                        div {
                                                            h4 {
                                                                "{title}"
                                                            }
                                                            p {
                                                                "{description}"
                                                            }
                                                        }
                                                        ul {
                                                            for (link_title, link_description) in links.iter().copied() {
                                                                li {
                                                                    NavigationMenu::Link {
                                                                        href: "#",
                                                                        h5 {
                                                                            "{link_title}"
                                                                        }
                                                                        p {
                                                                            "{link_description}"
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        NavigationMenu::Viewport {}
                                    }
                                }
                            }
                        }
                        NavigationMenu::Item {
                            value: "learn",
                            NavigationMenu::Trigger {
                                "Learn"
                                NavigationMenu::Icon {
                                    ChevronDown {
                                        size: 14,
                                    }
                                }
                            }
                            NavigationMenu::Content {
                                div {
                                    div {
                                        h4 {
                                            "Where teams usually start"
                                        }
                                        p {
                                            "These are the docs people reach for first when they are turning a prototype into shared UI."
                                        }
                                    }
                                    ul {
                                        for (title, description) in GUIDE_LINKS {
                                            li {
                                                NavigationMenu::Link {
                                                    href: "#",
                                                    h5 {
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
                        }
                        NavigationMenu::Item {
                            value: "releases",
                            NavigationMenu::Link {
                                href: "#",
                                "Releases"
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
            ),
        )
    };
    let generated_inline = render_code_with_controls("navigation-menu-nested-inline", &[], false);
    assert!(
        generated_inline.starts_with(
            "use iconoxus::lucide::ChevronDown;\nuse monoxus::NavigationMenu;\n\n"
        ),
        "{generated_inline}"
    );
    assert_eq!(preamble_of(&generated_inline), squash(pre_inline));
    assert_eq!(body_of(&generated_inline), squash(rsx_inline));
}
