use dioxus::prelude::*;
use iconoxus::lucide::{Info, X};
use monoxus::{Popover, PreviewCard};
use monoxus_site::stories::popover_story::PopoverAnimatingPanel;
use monoxus_site::stories::preview_card_story::{PreviewCardAnimatingPanel, PreviewCardTopicCard};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn popover_codegen_matches_rustc_compiled_golden() {
    // 1. popover (Default — Hero)
    let default = golden! {
        Popover {
            Popover::Trigger {
                "aria-label": "Shipping information",
                Info {
                    "aria-hidden": "true",
                }
            }
            Popover::Portal {
                Popover::Backdrop {}
                Popover::Positioner {
                    side_offset: 8.0,
                    Popover::Popup {
                        Popover::Arrow {}
                        Popover::Title {
                            "Free shipping"
                        }
                        Popover::Description {
                            "Orders over $50 arrive in 3–5 business days at no extra cost."
                        }
                        a {
                            href: "#shipping-policy",
                            "View shipping policy"
                        }
                        Popover::Close {
                            "aria-label": "Close",
                            X {
                                "aria-hidden": "true",
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("popover", &[], false);
    assert!(
        generated.starts_with("use iconoxus::lucide::{Info, X};\nuse monoxus::Popover;\n\nrsx! {"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default));

    let configured = golden! {
        Popover {
            modal: Popover::ModalMode::TrapFocus,
            Popover::Trigger {
                disabled: true,
                "aria-label": "Shipping information",
                Info {
                    "aria-hidden": "true",
                }
            }
            Popover::Portal {
                Popover::Backdrop {}
                Popover::Positioner {
                    side: Popover::Side::Top,
                    align: Popover::Align::Start,
                    side_offset: 12.0,
                    align_offset: 4.0,
                    Popover::Popup {
                        escape_key_down_behavior: Popover::DismissBehavior::Ignore,
                        interact_outside_behavior: Popover::DismissBehavior::Ignore,
                        Popover::Arrow {}
                        Popover::Title {
                            "Free shipping"
                        }
                        Popover::Description {
                            "Orders over $50 arrive in 3–5 business days at no extra cost."
                        }
                        a {
                            href: "#shipping-policy",
                            "View shipping policy"
                        }
                        Popover::Close {
                            disabled: true,
                            "aria-label": "Close",
                            X {
                                "aria-hidden": "true",
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls(
        "popover",
        &[
            ("modal", ControlValue::Choice(String::from("trap-focus"))),
            ("trigger_disabled", ControlValue::Boolean(true)),
            ("close_disabled", ControlValue::Boolean(true)),
            ("side", ControlValue::Choice(String::from("top"))),
            ("align", ControlValue::Choice(String::from("start"))),
            ("side_offset", ControlValue::Float(12.0)),
            ("align_offset", ControlValue::Float(4.0)),
            (
                "escape_key_down_behavior",
                ControlValue::Choice(String::from("ignore")),
            ),
            (
                "interact_outside_behavior",
                ControlValue::Choice(String::from("ignore")),
            ),
        ],
        false,
    );
    assert!(
        generated.contains("use monoxus::Popover;"),
        "{generated}"
    );
    assert!(
        !generated.contains("monoxus::foundation::"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(configured));

    // 2. popover-open-on-hover
    let hover = golden! {
        Popover {
            Popover::Trigger {
                open_on_hover: true,
                "aria-label": "Shipping information",
                Info {
                    "aria-hidden": "true",
                }
            }
            Popover::Portal {
                Popover::Positioner {
                    side_offset: 8.0,
                    Popover::Popup {
                        Popover::Arrow {}
                        Popover::Title {
                            "Free shipping"
                        }
                        Popover::Description {
                            "Orders over $50 arrive in 3–5 business days at no extra cost."
                        }
                        a {
                            href: "#shipping-policy",
                            "View shipping policy"
                        }
                        Popover::Close {
                            "aria-label": "Close",
                            X {
                                "aria-hidden": "true",
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("popover-open-on-hover", &[], false);
    assert_eq!(body_of(&generated), squash(hover));

    // 3. popover-detached-triggers
    let _compiled_detached: fn() -> Element = || {
        let handle = Popover::use_handle::<()>();
        rsx! {
            Popover::Trigger {
                handle: handle.clone(),
                "aria-label": "Shipping information",
                Info {
                    "aria-hidden": "true",
                }
            }
            Popover {
                handle: handle.clone(),
                Popover::Portal {
                    Popover::Positioner {
                        side_offset: 8.0,
                        Popover::Popup {
                            Popover::Arrow {}
                            Popover::Title {
                                "Free shipping"
                            }
                            Popover::Description {
                                "Orders over $50 arrive in 3–5 business days at no extra cost."
                            }
                            a {
                                href: "#shipping-policy",
                                "View shipping policy"
                            }
                            Popover::Close {
                                "aria-label": "Close",
                                X {
                                    "aria-hidden": "true",
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("popover-detached-triggers", &[], false);
    assert_eq!(
        squash(&preamble_of(&generated)),
        squash(stringify!(let handle = Popover::use_handle::<()>();))
    );

    // 4. popover-controlled-multiple-triggers
    let _compiled_controlled: fn() -> Element = || {
        let handle = Popover::use_handle::<String>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| Option::<String>::None);
        let active_source = handle
            .payload()
            .unwrap_or_else(|| String::from("Orders over $50 arrive in 3–5 business days at no extra cost."));
        rsx! {
            div {
                Popover::Trigger {
                    id: "popover-trigger-1",
                    handle: handle.clone(),
                    payload: Popover::Payload::new_eq(String::from("Orders over $50 arrive in 3–5 business days at no extra cost.")),
                    "Trigger 1"
                }
                Popover::Trigger {
                    id: "popover-trigger-2",
                    handle: handle.clone(),
                    payload: Popover::Payload::new_eq(String::from("Express 2-day delivery is available at checkout.")),
                    "Trigger 2"
                }
                Popover::Trigger {
                    id: "popover-trigger-3",
                    handle: handle.clone(),
                    payload: Popover::Payload::new_eq(String::from("International shipping available to 40+ countries.")),
                    "Trigger 3"
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        trigger_id.set(Some(String::from("popover-trigger-2")));
                        open.set(true);
                    },
                    "Open programmatically"
                }
            }
            Popover {
                handle: handle.clone(),
                open: open(),
                trigger_id: trigger_id(),
                on_open_change: move |next_open: bool| {
                    open.set(next_open);
                    trigger_id.set(if next_open { handle.active_trigger_id() } else { None });
                },
                Popover::Portal {
                    Popover::Positioner {
                        side_offset: 8.0,
                        Popover::Popup {
                            Popover::Arrow {}
                            Popover::Title { "Free shipping" }
                            Popover::Description { "{active_source}" }
                            a {
                                href: "#shipping-policy",
                                "View shipping policy"
                            }
                            Popover::Close {
                                "aria-label": "Close",
                                X { "aria-hidden": "true" }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("popover-controlled-multiple-triggers", &[], false);
    assert!(
        generated.contains("Payload::new_eq("),
        "{generated}"
    );
    assert!(generated.contains("Popover::Trigger"), "{generated}");

    // 5. popover-animating
    let _compiled_animating: fn() -> Element = || {
        let handle = Popover::use_handle::<String>();
        rsx! {
            div {
                Popover::Trigger {
                    handle: handle.clone(),
                    payload: Popover::Payload::new_eq(String::from("shipping")),
                    "Shipping"
                }
                Popover::Trigger {
                    handle: handle.clone(),
                    payload: Popover::Payload::new_eq(String::from("returns")),
                    "Returns"
                }
                Popover::Trigger {
                    handle: handle.clone(),
                    payload: Popover::Payload::new_eq(String::from("profile")),
                    "Profile"
                }
            }
            Popover {
                handle: handle.clone(),
                Popover::Portal {
                    Popover::Positioner {
                        side_offset: 8.0,
                        Popover::Popup {
                            Popover::Arrow {}
                            Popover::Viewport {
                                PopoverAnimatingPanel {}
                            }
                            Popover::Close {
                                "aria-label": "Close",
                                X { "aria-hidden": "true" }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("popover-animating", &[], false);
    assert!(generated.contains("Popover::Viewport"), "{generated}");
}

#[test]
fn preview_card_codegen_matches_rustc_compiled_golden() {
    // 1. preview-card (Default — Hero)
    let default = golden! {
        PreviewCard {
            p {
                "The principles of good "
                PreviewCard::Trigger {
                    href: "https://en.wikipedia.org/wiki/Typography",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "typography"
                }
                " remain in the digital age."
            }
            PreviewCard::Portal {
                PreviewCard::Backdrop {}
                PreviewCard::Positioner {
                    side_offset: 8.0,
                    PreviewCard::Popup {
                        PreviewCard::Arrow {}
                        PreviewCardTopicCard {
                            topic: String::from("typography"),
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("preview-card", &[], false);
    assert!(
        generated.starts_with("use monoxus::PreviewCard;\n\nrsx! {"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default));

    let configured = golden! {
        PreviewCard {
            open_delay: 250,
            close_delay: 150,
            disabled: true,
            ignore_non_keyboard_focus: false,
            p {
                "The principles of good "
                PreviewCard::Trigger {
                    disabled: true,
                    href: "https://en.wikipedia.org/wiki/Typography",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "typography"
                }
                " remain in the digital age."
            }
            PreviewCard::Portal {
                PreviewCard::Backdrop {}
                PreviewCard::Positioner {
                    side: PreviewCard::Side::Top,
                    align: PreviewCard::Align::End,
                    side_offset: 12.0,
                    align_offset: 4.0,
                    PreviewCard::Popup {
                        escape_key_down_behavior: PreviewCard::DismissBehavior::Ignore,
                        interact_outside_behavior: PreviewCard::DismissBehavior::DeferOtherwiseClose,
                        PreviewCard::Arrow {}
                        PreviewCardTopicCard {
                            topic: String::from("typography"),
                        }
                    }
                }
            }
        }
    };
    let generated_cfg = render_code_with_controls(
        "preview-card",
        &[
            ("open_delay", ControlValue::Integer(250)),
            ("close_delay", ControlValue::Integer(150)),
            ("disabled", ControlValue::Boolean(true)),
            ("ignore_non_keyboard_focus", ControlValue::Boolean(false)),
            ("trigger_disabled", ControlValue::Boolean(true)),
            ("side", ControlValue::Choice("top".into())),
            ("align", ControlValue::Choice("end".into())),
            ("side_offset", ControlValue::Float(12.0)),
            ("align_offset", ControlValue::Float(4.0)),
            (
                "escape_key_down_behavior",
                ControlValue::Choice("ignore".into()),
            ),
            (
                "interact_outside_behavior",
                ControlValue::Choice("defer-otherwise-close".into()),
            ),
        ],
        false,
    );
    assert!(
        generated_cfg.contains("PreviewCard::DismissBehavior::Ignore"),
        "{generated_cfg}"
    );
    assert_eq!(body_of(&generated_cfg), squash(configured));

    // 2. preview-card-detached-triggers
    let _compiled_detached: fn() -> Element = || {
        let handle = PreviewCard::use_handle::<()>();
        rsx! {
            p {
                "The principles of good "
                PreviewCard::Trigger {
                    handle: handle.clone(),
                    href: "https://en.wikipedia.org/wiki/Typography",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "typography"
                }
                " remain in the digital age."
            }
            PreviewCard {
                handle: handle.clone(),
                PreviewCard::Portal {
                    PreviewCard::Positioner {
                        side_offset: 8.0,
                        PreviewCard::Popup {
                            PreviewCard::Arrow {}
                            PreviewCardTopicCard { topic: String::from("typography") }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("preview-card-detached-triggers", &[], false);
    assert!(
        generated.contains("PreviewCard::use_handle::<()>()"),
        "{generated}"
    );

    // 3. preview-card-controlled-multiple-triggers
    let _compiled_controlled: fn() -> Element = || {
        let handle = PreviewCard::use_handle::<String>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| Option::<String>::None);
        let active_topic = handle
            .payload()
            .unwrap_or_else(|| String::from("typography"));
        rsx! {
            div {
                p {
                    "Discover "
                    PreviewCard::Trigger {
                        id: "trigger-1",
                        handle: handle.clone(),
                        href: "https://en.wikipedia.org/wiki/Typography",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        payload: PreviewCard::Payload::new_eq(String::from("typography")),
                        "typography"
                    }
                    ", "
                    PreviewCard::Trigger {
                        id: "trigger-2",
                        handle: handle.clone(),
                        href: "https://en.wikipedia.org/wiki/Industrial_design",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        payload: PreviewCard::Payload::new_eq(String::from("design")),
                        "design"
                    }
                    ", or "
                    PreviewCard::Trigger {
                        id: "trigger-3",
                        handle: handle.clone(),
                        href: "https://en.wikipedia.org/wiki/Art",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        payload: PreviewCard::Payload::new_eq(String::from("art")),
                        "art"
                    }
                    "."
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        trigger_id.set(Some(String::from("trigger-2")));
                        open.set(true);
                    },
                    "Open programmatically"
                }
            }
            PreviewCard {
                handle: handle.clone(),
                open: open(),
                trigger_id: trigger_id(),
                on_open_change: move |next_open: bool| {
                    open.set(next_open);
                    trigger_id.set(if next_open { handle.active_trigger_id() } else { None });
                },
                PreviewCard::Portal {
                    PreviewCard::Positioner {
                        side_offset: 8.0,
                        PreviewCard::Popup {
                            PreviewCard::Arrow {}
                            PreviewCardTopicCard { topic: active_topic }
                        }
                    }
                }
            }
        }
    };
    let generated =
        render_code_with_controls("preview-card-controlled-multiple-triggers", &[], false);
    assert!(
        generated.contains("Payload::new_eq("),
        "{generated}"
    );
    assert!(generated.contains("PreviewCard::Trigger"), "{generated}");

    // 4. preview-card-animating
    let _compiled_animating: fn() -> Element = || {
        let handle = PreviewCard::use_handle::<String>();
        rsx! {
            p {
                "Discover "
                PreviewCard::Trigger {
                    handle: handle.clone(),
                    href: "https://en.wikipedia.org/wiki/Typography",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    payload: PreviewCard::Payload::new_eq(String::from("typography")),
                    "typography"
                }
                ", "
                PreviewCard::Trigger {
                    handle: handle.clone(),
                    href: "https://en.wikipedia.org/wiki/Design",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    payload: PreviewCard::Payload::new_eq(String::from("design")),
                    "design"
                }
                ", or "
                PreviewCard::Trigger {
                    handle: handle.clone(),
                    href: "https://en.wikipedia.org/wiki/Art",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    payload: PreviewCard::Payload::new_eq(String::from("art")),
                    "art"
                }
                "."
            }
            PreviewCard {
                handle: handle.clone(),
                PreviewCard::Portal {
                    PreviewCard::Positioner {
                        side_offset: 8.0,
                        PreviewCard::Popup {
                            PreviewCard::Arrow {}
                            PreviewCard::Viewport {
                                PreviewCardAnimatingPanel {}
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("preview-card-animating", &[], false);
    assert!(generated.contains("PreviewCard::Viewport"), "{generated}");
}
