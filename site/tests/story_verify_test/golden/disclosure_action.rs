use dioxus::prelude::*;
use iconoxus::lucide::{
    Check, ChevronRight, ChevronsUpDown, ExternalLink, LoaderCircle, Plus, Sparkles,
};
use monoxus::{Accordion, Button, Collapsible, Select, Tabs, Toggle, ToggleGroup, Toolbar};
use storybooxus::storycore::ControlValue;

use super::{body_of, render_code_with_controls, squash};

#[test]
fn accordion_codegen_matches_rustc_compiled_golden() {
    let default_acc = golden! {
        Accordion {
            Accordion::Item {
                Accordion::Header {
                    Accordion::Trigger {
                        "What is Monoxus?"
                        Plus {
                            "aria-hidden": "true",
                        }
                    }
                }
                Accordion::Panel {
                    div {
                        "Monoxus is a library of high-quality headless Dioxus primitives for design systems and web or native apps."
                    }
                }
            }
            Accordion::Item {
                Accordion::Header {
                    Accordion::Trigger {
                        "How do I get started?"
                        Plus {
                            "aria-hidden": "true",
                        }
                    }
                }
                Accordion::Panel {
                    div {
                        "Head to the “Quick start” guide in the docs. If you’ve used unstyled libraries before, you’ll feel at home."
                    }
                }
            }
            Accordion::Item {
                Accordion::Header {
                    Accordion::Trigger {
                        "Can I use it for my project?"
                        Plus {
                            "aria-hidden": "true",
                        }
                    }
                }
                Accordion::Panel {
                    div {
                        "Of course! Monoxus is free and open source."
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("accordion", &[], false);
    assert!(generated.contains("use monoxus::Accordion;"), "{generated}");
    assert_eq!(body_of(&generated), squash(default_acc));

    let multiple_acc = golden! {
        Accordion {
            multiple: true,
            Accordion::Item {
                Accordion::Header {
                    Accordion::Trigger {
                        "What is Monoxus?"
                        Plus {
                            "aria-hidden": "true",
                        }
                    }
                }
                Accordion::Panel {
                    div {
                        "Monoxus is a library of high-quality headless Dioxus primitives for design systems and web or native apps."
                    }
                }
            }
            Accordion::Item {
                Accordion::Header {
                    Accordion::Trigger {
                        "How do I get started?"
                        Plus {
                            "aria-hidden": "true",
                        }
                    }
                }
                Accordion::Panel {
                    div {
                        "Head to the “Quick start” guide in the docs. If you’ve used unstyled libraries before, you’ll feel at home."
                    }
                }
            }
            Accordion::Item {
                Accordion::Header {
                    Accordion::Trigger {
                        "Can I use it for my project?"
                        Plus {
                            "aria-hidden": "true",
                        }
                    }
                }
                Accordion::Panel {
                    div {
                        "Of course! Monoxus is free and open source."
                    }
                }
            }
        }
    };
    let generated_multi = render_code_with_controls("accordion-multiple", &[], false);
    assert_eq!(body_of(&generated_multi), squash(multiple_acc));

    let huf_acc = golden! {
        Accordion {
            hidden_until_found: true,
            Accordion::Item {
                Accordion::Header {
                    Accordion::Trigger {
                        "How long does shipping take?"
                        Plus {
                            "aria-hidden": "true",
                        }
                    }
                }
                Accordion::Panel {
                    div {
                        "Standard shipping takes 3–5 business days. Express delivery arrives in 1–2 business days."
                    }
                }
            }
            Accordion::Item {
                Accordion::Header {
                    Accordion::Trigger {
                        "What is your return policy?"
                        Plus {
                            "aria-hidden": "true",
                        }
                    }
                }
                Accordion::Panel {
                    div {
                        "You can return any item within 30 days of delivery. Opened items may be subject to a 10% restocking fee."
                    }
                }
            }
            Accordion::Item {
                Accordion::Header {
                    Accordion::Trigger {
                        "Do you ship internationally?"
                        Plus {
                            "aria-hidden": "true",
                        }
                    }
                }
                Accordion::Panel {
                    div {
                        "Yes, we ship to over 40 countries. International orders typically arrive within 7–14 business days."
                    }
                }
            }
        }
    };
    let generated_huf = render_code_with_controls("accordion-hidden-until-found", &[], false);
    assert_eq!(body_of(&generated_huf), squash(huf_acc));
}

#[test]
fn collapsible_codegen_matches_rustc_compiled_golden() {
    let default_col = golden! {
        Collapsible {
            Collapsible::Trigger {
                "Recovery keys"
                ChevronRight {
                    "aria-hidden": "true",
                }
            }
            Collapsible::Panel {
                div {
                    div {
                        "alien-bean-pasta"
                    }
                    div {
                        "wild-irish-burrito"
                    }
                    div {
                        "horse-battery-staple"
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("collapsible", &[], false);
    assert!(generated.contains("use monoxus::Collapsible;"), "{generated}");
    assert_eq!(body_of(&generated), squash(default_col));

    let configured_col = golden! {
        Collapsible {
            disabled: true,
            Collapsible::Trigger {
                "Recovery keys"
                ChevronRight {
                    "aria-hidden": "true",
                }
            }
            Collapsible::Panel {
                hidden_until_found: true,
                div {
                    div {
                        "alien-bean-pasta"
                    }
                    div {
                        "wild-irish-burrito"
                    }
                    div {
                        "horse-battery-staple"
                    }
                }
            }
        }
    };
    let generated_cfg = render_code_with_controls(
        "collapsible",
        &[
            ("disabled", ControlValue::Boolean(true)),
            ("hidden_until_found", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert_eq!(body_of(&generated_cfg), squash(configured_col));
}

#[test]
fn button_codegen_matches_rustc_compiled_golden() {
    // 1. button (Default + pending + focusable_when_disabled + string-literal import guard)
    let default = golden! {
        Button {
            "Continue"
        }
    };
    let generated = render_code_with_controls("button", &[], false);
    assert!(generated.starts_with("use monoxus::Button;\n\nrsx! {"), "{generated}");
    assert_eq!(body_of(&generated), squash(default));

    // String-literal import guard: label "LoaderCircle" while pending=false must not import LoaderCircle.
    let literal_trap = render_code_with_controls(
        "button",
        &[("label", ControlValue::Text(String::from("LoaderCircle")))],
        false,
    );
    assert!(
        !literal_trap.contains("use iconoxus::lucide::LoaderCircle;"),
        "{literal_trap}"
    );
    assert!(literal_trap.contains("\"LoaderCircle\""), "{literal_trap}");

    let pending = golden! {
        Button {
            pending: true,
            focusable_when_disabled: true,
            LoaderCircle {
                "aria-hidden": "true",
            }
            "Continue"
        }
    };
    let generated = render_code_with_controls(
        "button",
        &[
            ("pending", ControlValue::Boolean(true)),
            ("focusable_when_disabled", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert!(generated.contains("use iconoxus::lucide::LoaderCircle;"), "{generated}");
    assert_eq!(body_of(&generated), squash(pending));

    // 2. button-link
    let link = golden! {
        Button {
            href: "https://github.com/spanlane/monoxus",
            target: "_blank",
            rel: "noopener noreferrer",
            "GitHub"
            ExternalLink {
                "aria-hidden": "true",
            }
        }
    };
    let generated = render_code_with_controls("button-link", &[], false);
    assert!(generated.contains("use iconoxus::lucide::ExternalLink;"), "{generated}");
    assert_eq!(body_of(&generated), squash(link));

    // 3. button-icon
    let icon_default = golden! {
        Button {
            Sparkles {
                "aria-hidden": "true",
            }
            "Generate"
        }
    };
    let generated = render_code_with_controls("button-icon", &[], false);
    assert!(generated.contains("use iconoxus::lucide::Sparkles;"), "{generated}");
    assert!(!generated.contains("LoaderCircle"), "{generated}");
    assert_eq!(body_of(&generated), squash(icon_default));

    let icon_pending = golden! {
        Button {
            pending: true,
            LoaderCircle {
                "aria-hidden": "true",
            }
            "Generate"
        }
    };
    let generated = render_code_with_controls(
        "button-icon",
        &[("pending", ControlValue::Boolean(true))],
        false,
    );
    assert!(generated.contains("use iconoxus::lucide::LoaderCircle;"), "{generated}");
    assert!(!generated.contains("Sparkles"), "{generated}");
    assert_eq!(body_of(&generated), squash(icon_pending));

    // 4. button-async
    let async_btn = golden! {
        Button {
            on_action: |_| async { futures_timer::Delay::new(std::time::Duration::from_millis(800)).await; },
            "Save changes"
        }
    };
    let generated = render_code_with_controls("button-async", &[], false);
    assert!(generated.starts_with("use monoxus::Button;\n\nrsx! {"), "{generated}");
    assert_eq!(body_of(&generated), squash(async_btn));
}

#[test]
fn tabs_codegen_matches_rustc_compiled_golden() {
    // 1. tabs (Default — Hero)
    let default = golden! {
        Tabs {
            default_value: "overview",
            Tabs::List {
                Tabs::Tab {
                    value: "overview",
                    "Overview"
                }
                Tabs::Tab {
                    value: "projects",
                    "Projects"
                }
                Tabs::Tab {
                    value: "account",
                    "Account"
                }
                Tabs::Indicator {}
            }
            div {
                Tabs::Panel {
                    value: "overview",
                    p {
                        "Workspace stats and activity."
                    }
                }
                Tabs::Panel {
                    value: "projects",
                    p {
                        "Milestones and deadlines."
                    }
                }
                Tabs::Panel {
                    value: "account",
                    p {
                        "Profile and preferences."
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("tabs", &[], false);
    assert!(
        generated.starts_with("use monoxus::Tabs;\n\nrsx! {"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default));

    // Customized controls
    let customized = golden! {
        Tabs {
            default_value: "overview",
            orientation: Tabs::Orientation::Vertical,
            disabled: true,
            Tabs::List {
                activate_on_focus: true,
                loop_focus: false,
                Tabs::Tab {
                    value: "overview",
                    "Overview"
                }
                Tabs::Tab {
                    value: "projects",
                    "Projects"
                }
                Tabs::Tab {
                    value: "account",
                    disabled: true,
                    "Account"
                }
                Tabs::Indicator {}
            }
            div {
                Tabs::Panel {
                    value: "overview",
                    keep_mounted: true,
                    p {
                        "Workspace stats and activity."
                    }
                }
                Tabs::Panel {
                    value: "projects",
                    keep_mounted: true,
                    p {
                        "Milestones and deadlines."
                    }
                }
                Tabs::Panel {
                    value: "account",
                    keep_mounted: true,
                    p {
                        "Profile and preferences."
                    }
                }
            }
        }
    };
    let generated_custom = render_code_with_controls(
        "tabs",
        &[
            ("orientation", ControlValue::Choice(String::from("vertical"))),
            ("disabled", ControlValue::Boolean(true)),
            ("activate_on_focus", ControlValue::Boolean(true)),
            ("loop_focus", ControlValue::Boolean(false)),
            ("third_tab_disabled", ControlValue::Boolean(true)),
            ("keep_mounted", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert_eq!(body_of(&generated_custom), squash(customized));

    // 2. tabs-animated-panels
    let animated = golden! {
        Tabs {
            default_value: "overview",
            Tabs::List {
                Tabs::Tab {
                    value: "overview",
                    "Overview"
                }
                Tabs::Tab {
                    value: "projects",
                    "Projects"
                }
                Tabs::Tab {
                    value: "account",
                    "Account"
                }
                Tabs::Indicator {}
            }
            div {
                Tabs::Panel {
                    value: "overview",
                    p {
                        "Workspace stats and activity."
                    }
                }
                Tabs::Panel {
                    value: "projects",
                    p {
                        "Milestones and deadlines."
                    }
                }
                Tabs::Panel {
                    value: "account",
                    p {
                        "Profile and preferences."
                    }
                }
            }
        }
    };
    let generated_animated = render_code_with_controls("tabs-animated-panels", &[], false);
    assert!(
        generated_animated.starts_with("use monoxus::Tabs;\n\nrsx! {"),
        "{generated_animated}"
    );
    assert_eq!(body_of(&generated_animated), squash(animated));
}

#[test]
fn toolbar_codegen_matches_rustc_compiled_golden() {
    // 1. toolbar (Default — Hero)
    let default = golden! {
        Toolbar {
            ToggleGroup {
                "aria-label": "Alignment",
                Toggle {
                    value: "align-left",
                    "aria-label": "Align left",
                    "Align Left"
                }
                Toggle {
                    value: "align-right",
                    "aria-label": "Align right",
                    "Align Right"
                }
            }
            Toolbar::Separator {}
            Toolbar::Group {
                "aria-label": "Numerical format",
                Toolbar::Button {
                    "aria-label": "Format as currency",
                    "$"
                }
                Toolbar::Button {
                    "aria-label": "Format as percent",
                    "%"
                }
            }
            Toolbar::Separator {}
            Select {
                default_value: "Helvetica",
                Toolbar::Button {
                    child: move |tb_attrs: Vec<Attribute>| rsx! {
                        Select::Trigger {
                            attributes: tb_attrs,
                            Select::Value {}
                            Select::Icon {
                                ChevronsUpDown {
                                    size: 14
                                }
                            }
                        }
                    },
                }
                Select::Portal {
                    Select::Positioner {
                        side_offset: 4.0,
                        Select::Popup {
                            Select::List {
                                Select::Item {
                                    value: "Helvetica",
                                    Select::ItemIndicator {
                                        Check {
                                            size: 14,
                                        }
                                    }
                                    Select::ItemText {
                                        "Helvetica"
                                    }
                                }
                                Select::Item {
                                    value: "Arial",
                                    Select::ItemIndicator {
                                        Check {
                                            size: 14,
                                        }
                                    }
                                    Select::ItemText {
                                        "Arial"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Toolbar::Separator {}
            Toolbar::Link {
                href: "#",
                "Edited 51m ago"
            }
        }
    };
    let generated = render_code_with_controls("toolbar", &[], false);
    assert!(
        generated.starts_with(
            "use iconoxus::lucide::{Check, ChevronsUpDown};\nuse monoxus::{Select, Toggle, ToggleGroup, Toolbar};\n\nrsx! {"
        ),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default));

    // Customized controls
    let generated_custom = render_code_with_controls(
        "toolbar",
        &[
            ("orientation", ControlValue::Choice(String::from("vertical"))),
            ("loop_focus", ControlValue::Boolean(false)),
            ("disabled", ControlValue::Boolean(true)),
            ("button_disabled", ControlValue::Boolean(true)),
            ("focusable_when_disabled", ControlValue::Boolean(false)),
            ("group_disabled", ControlValue::Boolean(true)),
        ],
        false,
    );
    for expected_prop in [
        "orientation: Toolbar::Orientation::Vertical,",
        "loop_focus: false,",
        "disabled: true,",
        "focusable_when_disabled: false,",
    ] {
        assert!(
            generated_custom.contains(expected_prop),
            "expected `{expected_prop}` in customized toolbar codegen:\n{generated_custom}"
        );
    }
}
