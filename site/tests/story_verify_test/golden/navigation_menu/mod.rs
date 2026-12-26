mod nested_inline;

use dioxus::prelude::*;
use iconoxus::lucide::{ChevronDown, ChevronRight};
use monoxus::NavigationMenu;
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
#[allow(clippy::type_complexity)]
fn navigation_menu_codegen_matches_rustc_compiled_golden() {
    // 1. navigation-menu (Default — Hero)
    let (pre_default, rsx_default) = {
        const OVERVIEW_LINKS: [(&str, &str); 4] = [
            ("Quick Start", "Install and assemble your first component."),
            (
                "Accessibility",
                "Learn how accessible primitives handle focus and semantics.",
            ),
            (
                "Releases",
                "See what is new in the latest Monoxus versions.",
            ),
            (
                "About",
                "Learn more about Monoxus and its headless architecture.",
            ),
        ];
        const HANDBOOK_LINKS: [(&str, &str); 3] = [
            (
                "Styling",
                "Style components with plain CSS, Tailwind CSS, or custom tokens.",
            ),
            (
                "Animation",
                "Animate panels with CSS transitions, keyframes, or spring physics.",
            ),
            (
                "Composition",
                "Replace and compose parts with your own existing components.",
            ),
        ];
        let _compiled: fn() -> Element = || {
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
        };
        (
            stringify!(
                const OVERVIEW_LINKS: [(&str, &str); 4] = [
                    ("Quick Start", "Install and assemble your first component."),
                    ("Accessibility", "Learn how accessible primitives handle focus and semantics."),
                    ("Releases", "See what is new in the latest Monoxus versions."),
                    ("About", "Learn more about Monoxus and its headless architecture."),
                ];
                const HANDBOOK_LINKS: [(&str, &str); 3] = [
                    ("Styling", "Style components with plain CSS, Tailwind CSS, or custom tokens."),
                    ("Animation", "Animate panels with CSS transitions, keyframes, or spring physics.",),
                    ("Composition", "Replace and compose parts with your own existing components."),
                ];
            ),
            stringify!(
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
            ),
        )
    };
    let generated = render_code_with_controls("navigation-menu", &[], false);
    assert!(
        generated.starts_with(
            "use iconoxus::lucide::ChevronDown;\nuse monoxus::NavigationMenu;\n\n"
        ),
        "{generated}"
    );
    assert_eq!(preamble_of(&generated), squash(pre_default));
    assert_eq!(body_of(&generated), squash(rsx_default));

    // Customized controls on default story
    let generated_custom = render_code_with_controls(
        "navigation-menu",
        &[
            ("orientation", ControlValue::Choice(String::from("vertical"))),
            (
                "activation_mode",
                ControlValue::Choice(String::from("manual")),
            ),
            ("delay", ControlValue::Integer(150)),
            ("close_delay", ControlValue::Integer(200)),
            ("close_on_click", ControlValue::Boolean(true)),
            ("trigger_disabled", ControlValue::Boolean(true)),
            ("link_active", ControlValue::Boolean(true)),
            ("side", ControlValue::Choice(String::from("top"))),
            ("align", ControlValue::Choice(String::from("start"))),
            ("side_offset", ControlValue::Float(16.0)),
            ("align_offset", ControlValue::Float(-4.0)),
            (
                "escape_keydown_behavior",
                ControlValue::Choice(String::from("ignore")),
            ),
            (
                "interact_outside_behavior",
                ControlValue::Choice(String::from("ignore")),
            ),
        ],
        false,
    );
    for expected_prop in [
        "orientation: NavigationMenu::Orientation::Vertical,",
        "activation_mode: NavigationMenu::ActivationMode::Manual,",
        "delay: 150,",
        "close_delay: 200,",
        "close_on_click: true,",
        "disabled: true,",
        "active: true,",
        "side: NavigationMenu::Side::Top,",
        "align: NavigationMenu::Align::Start,",
        "side_offset: 16.0,",
        "align_offset: -4.0,",
        "escape_keydown_behavior: NavigationMenu::OutsideBehavior::Ignore,",
        "interact_outside_behavior: NavigationMenu::OutsideBehavior::Ignore,",
    ] {
        assert!(
            generated_custom.contains(expected_prop),
            "expected `{expected_prop}` in customized navigation-menu codegen:\n{generated_custom}"
        );
    }

    // 2. navigation-menu-nested
    let (pre_nested, rsx_nested) = {
        const OVERVIEW_LINKS: [(&str, &str); 3] = [
            ("Quick Start", "Install and assemble your first component."),
            (
                "Accessibility",
                "Learn how accessible primitives handle focus and semantics.",
            ),
            (
                "Releases",
                "See what is new in the latest Monoxus versions.",
            ),
        ];
        const HANDBOOK_LINKS: [(&str, &str); 3] = [
            (
                "Styling",
                "Style components with plain CSS, Tailwind CSS, or custom tokens.",
            ),
            (
                "Animation",
                "Animate panels with CSS transitions, keyframes, or spring physics.",
            ),
            (
                "Composition",
                "Replace and compose parts with your own existing components.",
            ),
        ];
        let _compiled: fn() -> Element = || {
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
                                    li {
                                        NavigationMenu {
                                            orientation: NavigationMenu::Orientation::Vertical,
                                            NavigationMenu::List {
                                                NavigationMenu::Item {
                                                    value: "handbook",
                                                    NavigationMenu::Trigger {
                                                        span {
                                                            "Handbook"
                                                        }
                                                        p {
                                                            "How to use Monoxus effectively."
                                                        }
                                                        NavigationMenu::Icon {
                                                            ChevronRight {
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
                                            }
                                            NavigationMenu::Portal {
                                                NavigationMenu::Positioner {
                                                    side: NavigationMenu::Side::Right,
                                                    align: NavigationMenu::Align::End,
                                                    side_offset: 8.0,
                                                    align_offset: -8.0,
                                                    NavigationMenu::Popup {
                                                        NavigationMenu::Viewport {}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    NavigationMenu::Portal {
                        NavigationMenu::Positioner {
                            side_offset: 10.0,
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
                const OVERVIEW_LINKS: [(&str, &str); 3] = [
                    ("Quick Start", "Install and assemble your first component."),
                    ("Accessibility", "Learn how accessible primitives handle focus and semantics."),
                    ("Releases", "See what is new in the latest Monoxus versions."),
                ];
                const HANDBOOK_LINKS: [(&str, &str); 3] = [
                    ("Styling", "Style components with plain CSS, Tailwind CSS, or custom tokens."),
                    ("Animation", "Animate panels with CSS transitions, keyframes, or spring physics.",),
                    ("Composition", "Replace and compose parts with your own existing components."),
                ];
            ),
            stringify!(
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
                                    li {
                                        NavigationMenu {
                                            orientation: NavigationMenu::Orientation::Vertical,
                                            NavigationMenu::List {
                                                NavigationMenu::Item {
                                                    value: "handbook",
                                                    NavigationMenu::Trigger {
                                                        span {
                                                            "Handbook"
                                                        }
                                                        p {
                                                            "How to use Monoxus effectively."
                                                        }
                                                        NavigationMenu::Icon {
                                                            ChevronRight {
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
                                            }
                                            NavigationMenu::Portal {
                                                NavigationMenu::Positioner {
                                                    side: NavigationMenu::Side::Right,
                                                    align: NavigationMenu::Align::End,
                                                    side_offset: 8.0,
                                                    align_offset: -8.0,
                                                    NavigationMenu::Popup {
                                                        NavigationMenu::Viewport {}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    NavigationMenu::Portal {
                        NavigationMenu::Positioner {
                            side_offset: 10.0,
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
    let generated_nested = render_code_with_controls("navigation-menu-nested", &[], false);
    assert!(
        generated_nested.starts_with(
            "use iconoxus::lucide::{ChevronDown, ChevronRight};\nuse monoxus::NavigationMenu;\n\n"
        ),
        "{generated_nested}"
    );
    assert_eq!(preamble_of(&generated_nested), squash(pre_nested));
    assert_eq!(body_of(&generated_nested), squash(rsx_nested));


    nested_inline::verify_nested_inline();
}
