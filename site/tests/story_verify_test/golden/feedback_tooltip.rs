use std::time::Duration;

use dioxus::prelude::*;
use iconoxus::lucide::{Bold, Headphones, Italic, Timer, Trash, Underline};
use monoxus::{Toast, Tooltip};
use monoxus_site::stories::toast_story::{
    ToastAnchoredCopyButton, ToastAnchoredList, ToastCustomList, ToastCustomPositionList,
    ToastCustomPositionTrigger, ToastCustomTrigger, ToastDeduplicateList,
    ToastDeduplicateTrigger, ToastHeroList, ToastHeroTrigger, ToastPromiseList,
    ToastPromiseTrigger, ToastUndoList, ToastUndoTrigger, ToastVaryingHeightsList,
    ToastVaryingHeightsTrigger,
};
use monoxus_site::stories::tooltip_story::TooltipAnimatingPanel;
use storybooxus::storycore::ControlValue;

use super::{body_of, render_code_with_controls, squash};

#[test]
fn toast_codegen_matches_rustc_compiled_golden() {
    // 1. toast (Default — Hero)
    let default_toast = golden! {
        Toast::Provider {
            ToastHeroTrigger {}
            Toast::Portal {
                Toast::Viewport {
                    ToastHeroList {}
                }
            }
        }
    };
    let generated = render_code_with_controls("toast", &[], false);
    assert!(
        generated.starts_with(
            "use monoxus::Toast;\nuse monoxus_site::stories::toast_story::{ToastHeroList, ToastHeroTrigger};\n\nrsx! {"
        ),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default_toast));

    let modified_toast = golden! {
        Toast::Provider {
            timeout: Duration::from_millis(8000),
            limit: 5,
            expand: true,
            ToastHeroTrigger {}
            Toast::Portal {
                Toast::Viewport {
                    ToastHeroList {
                        dismissible: false,
                        swipe_direction: vec![Toast::SwipeDirection::Top],
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls(
        "toast",
        &[
            ("timeout_ms", ControlValue::Integer(8000)),
            ("limit", ControlValue::Integer(5)),
            ("expand", ControlValue::Boolean(true)),
            ("dismissible", ControlValue::Boolean(false)),
            ("swipe_direction", ControlValue::Choice(String::from("up"))),
        ],
        false,
    );
    assert!(generated.contains("use std::time::Duration;"), "{generated}");
    assert_eq!(body_of(&generated), squash(modified_toast));

    // 2. toast-anchored
    let _compiled_anchored: fn() -> Element = || {
        let anchored_manager = use_hook(Toast::create_manager);
        rsx! {
            Toast::Provider {
                toast_manager: anchored_manager.clone(),
                Toast::Portal {
                    Toast::Viewport {
                        ToastAnchoredList {
                            side_offset: 10.0,
                        }
                    }
                }
                ToastAnchoredCopyButton {}
            }
        }
    };
    let generated = render_code_with_controls("toast-anchored", &[], false);
    assert!(generated.contains("ToastAnchoredList"), "{generated}");
    assert!(generated.contains("ToastAnchoredCopyButton"), "{generated}");
    assert!(generated.contains("let anchored_manager = use_hook(Toast::create_manager);"), "{generated}");

    // 3. toast-custom-position
    let default_pos = golden! {
        Toast::Provider {
            ToastCustomPositionTrigger {
                position: Toast::Position::TopCenter,
            }
            Toast::Portal {
                Toast::Viewport {
                    position: Toast::Position::TopCenter,
                    ToastCustomPositionList {
                        position: Toast::Position::TopCenter,
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("toast-custom-position", &[], false);
    assert_eq!(body_of(&generated), squash(default_pos));

    // 4. toast-undo
    let default_undo = golden! {
        Toast::Provider {
            ToastUndoTrigger {}
            Toast::Portal {
                Toast::Viewport {
                    ToastUndoList {}
                }
            }
        }
    };
    let generated = render_code_with_controls("toast-undo", &[], false);
    assert_eq!(body_of(&generated), squash(default_undo));

    // 5. toast-promise
    let default_promise = golden! {
        Toast::Provider {
            ToastPromiseTrigger {}
            Toast::Portal {
                Toast::Viewport {
                    ToastPromiseList {}
                }
            }
        }
    };
    let generated = render_code_with_controls("toast-promise", &[], false);
    assert_eq!(body_of(&generated), squash(default_promise));

    // 6. toast-custom
    let default_custom = golden! {
        Toast::Provider {
            ToastCustomTrigger {}
            Toast::Portal {
                Toast::Viewport {
                    ToastCustomList {}
                }
            }
        }
    };
    let generated = render_code_with_controls("toast-custom", &[], false);
    assert_eq!(body_of(&generated), squash(default_custom));

    // 7. toast-deduplicate
    let default_dedup = golden! {
        Toast::Provider {
            ToastDeduplicateTrigger {}
            Toast::Portal {
                Toast::Viewport {
                    ToastDeduplicateList {}
                }
            }
        }
    };
    let generated = render_code_with_controls("toast-deduplicate", &[], false);
    assert_eq!(body_of(&generated), squash(default_dedup));

    // 8. toast-varying-heights
    let default_varying = golden! {
        Toast::Provider {
            ToastVaryingHeightsTrigger {}
            Toast::Portal {
                Toast::Viewport {
                    ToastVaryingHeightsList {}
                }
            }
        }
    };
    let generated = render_code_with_controls("toast-varying-heights", &[], false);
    assert_eq!(body_of(&generated), squash(default_varying));
}

#[test]
fn tooltip_codegen_matches_rustc_compiled_golden() {
    // 1. tooltip (Default — Hero)
    let default_tooltip = golden! {
        Tooltip::Provider {
            div {
                Tooltip {
                    Tooltip::Trigger {
                        aria_label: "Bold",
                        Bold { size: "16", "aria-hidden": "true", }
                    }
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            side_offset: 11.0,
                            Tooltip::Popup {
                                Tooltip::Arrow {}
                                "Bold"
                            }
                        }
                    }
                }
                Tooltip {
                    Tooltip::Trigger {
                        aria_label: "Italic",
                        Italic { size: "16", "aria-hidden": "true", }
                    }
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            side_offset: 11.0,
                            Tooltip::Popup {
                                Tooltip::Arrow {}
                                "Italic"
                            }
                        }
                    }
                }
                Tooltip {
                    Tooltip::Trigger {
                        aria_label: "Underline",
                        Underline { size: "16", "aria-hidden": "true", }
                    }
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            side_offset: 11.0,
                            Tooltip::Popup {
                                Tooltip::Arrow {}
                                "Underline"
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("tooltip", &[], false);
    assert!(
        generated.starts_with("use iconoxus::lucide::{Bold, Italic, Underline};\nuse monoxus::Tooltip;\n\nrsx! {"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default_tooltip));

    let modified_tooltip = golden! {
        Tooltip::Provider {
            delay: 200,
            close_delay: 150,
            timeout: 500,
            close_on_trigger_click: false,
            div {
                Tooltip {
                    disabled: true,
                    disable_hoverable_popup: true,
                    track_cursor_axis: Tooltip::TrackCursorAxis::X,
                    Tooltip::Trigger {
                        disabled: true,
                        aria_label: "Bold",
                        Bold { size: "16", "aria-hidden": "true", }
                    }
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            side: Tooltip::Side::Bottom,
                            align: Tooltip::Align::End,
                            side_offset: 16.0,
                            align_offset: 4.0,
                            Tooltip::Popup {
                                escape_key_down_behavior: Tooltip::DismissBehavior::Ignore,
                                interact_outside_behavior: Tooltip::DismissBehavior::DeferOtherwiseClose,
                                Tooltip::Arrow {}
                                "Strong"
                            }
                        }
                    }
                }
                Tooltip {
                    Tooltip::Trigger {
                        aria_label: "Italic",
                        Italic { size: "16", "aria-hidden": "true", }
                    }
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            side_offset: 11.0,
                            Tooltip::Popup {
                                Tooltip::Arrow {}
                                "Italic"
                            }
                        }
                    }
                }
                Tooltip {
                    Tooltip::Trigger {
                        aria_label: "Underline",
                        Underline { size: "16", "aria-hidden": "true", }
                    }
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            side_offset: 11.0,
                            Tooltip::Popup {
                                Tooltip::Arrow {}
                                "Underline"
                            }
                        }
                    }
                }
            }
        }
    };
    let generated_mod = render_code_with_controls(
        "tooltip",
        &[
            ("tooltip_text", ControlValue::Text(String::from("Strong"))),
            ("disabled", ControlValue::Boolean(true)),
            ("trigger_disabled", ControlValue::Boolean(true)),
            ("delay", ControlValue::Integer(200)),
            ("close_delay", ControlValue::Integer(150)),
            ("timeout", ControlValue::Integer(500)),
            ("disable_hoverable_popup", ControlValue::Boolean(true)),
            ("close_on_trigger_click", ControlValue::Boolean(false)),
            ("track_cursor_axis", ControlValue::Choice("x".into())),
            ("side", ControlValue::Choice("bottom".into())),
            ("align", ControlValue::Choice("end".into())),
            ("side_offset", ControlValue::Float(16.0)),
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
        generated_mod.contains("Tooltip::DismissBehavior::Ignore"),
        "{generated_mod}"
    );
    assert_eq!(body_of(&generated_mod), squash(modified_tooltip));

    // 2. tooltip-detached-triggers
    let _compiled_detached: fn() -> Element = || {
        let handle = Tooltip::use_handle::<()>();
        rsx! {
            Tooltip::Provider {
                Tooltip::Trigger {
                    handle: handle.clone(),
                    aria_label: "Delete",
                    Trash { size: "16", "aria-hidden": "true", }
                }
                Tooltip {
                    handle: handle.clone(),
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            side_offset: 11.0,
                            Tooltip::Popup {
                                Tooltip::Arrow {}
                                "Delete"
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("tooltip-detached-triggers", &[], false);
    assert!(generated.contains("Tooltip::use_handle::<()>()"), "{generated}");

    // 3. tooltip-controlled-multiple-triggers
    let _compiled_controlled: fn() -> Element = || {
        let handle = Tooltip::use_handle::<String>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| Option::<String>::None);
        let active_label = handle.payload().unwrap_or_else(|| String::from("Bold"));
        rsx! {
            Tooltip::Provider {
                div {
                    div {
                        Tooltip::Trigger {
                            id: "trigger-1",
                            handle: handle.clone(),
                            payload: Tooltip::Payload::new_eq(String::from("Bold")),
                            aria_label: "Bold",
                            Bold { size: "16", "aria-hidden": "true", }
                        }
                        Tooltip::Trigger {
                            id: "trigger-2",
                            handle: handle.clone(),
                            payload: Tooltip::Payload::new_eq(String::from("Italic")),
                            aria_label: "Italic",
                            Italic { size: "16", "aria-hidden": "true", }
                        }
                        Tooltip::Trigger {
                            id: "trigger-3",
                            handle: handle.clone(),
                            payload: Tooltip::Payload::new_eq(String::from("Underline")),
                            aria_label: "Underline",
                            Underline { size: "16", "aria-hidden": "true", }
                        }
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
                Tooltip {
                    handle: handle.clone(),
                    open: open(),
                    trigger_id: trigger_id(),
                    on_open_change: move |next_open: bool| {
                        open.set(next_open);
                        trigger_id.set(if next_open { handle.active_trigger_id() } else { None });
                    },
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            side_offset: 11.0,
                            Tooltip::Popup {
                                Tooltip::Arrow {}
                                "{active_label}"
                            }
                        }
                    }
                }
            }
        }
    };
    let generated =
        render_code_with_controls("tooltip-controlled-multiple-triggers", &[], false);
    assert!(
        generated.contains("Tooltip::Payload::new_eq("),
        "{generated}"
    );
    assert!(generated.contains("Tooltip::Trigger"), "{generated}");

    // 4. tooltip-animating
    let _compiled_animating: fn() -> Element = || {
        let handle = Tooltip::use_handle::<String>();
        rsx! {
            Tooltip::Provider {
                div {
                    Tooltip::Trigger {
                        handle: handle.clone(),
                        payload: Tooltip::Payload::new_eq(String::from(
                            "Listen to audio preview",
                        )),
                        aria_label: "Listen to audio preview",
                        Headphones { size: "16", "aria-hidden": "true", }
                    }
                    Tooltip::Trigger {
                        handle: handle.clone(),
                        payload: Tooltip::Payload::new_eq(String::from("Set a timer")),
                        aria_label: "Set a timer",
                        Timer { size: "16", "aria-hidden": "true", }
                    }
                    Tooltip::Trigger {
                        handle: handle.clone(),
                        payload: Tooltip::Payload::new_eq(String::from(
                            "Delete: This action cannot be undone",
                        )),
                        aria_label: "Delete: This action cannot be undone",
                        Trash { size: "16", "aria-hidden": "true", }
                    }
                }
                Tooltip {
                    handle: handle.clone(),
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            side_offset: 11.0,
                            Tooltip::Popup {
                                Tooltip::Arrow {}
                                Tooltip::Viewport {
                                    TooltipAnimatingPanel {}
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("tooltip-animating", &[], false);
    assert!(generated.contains("Tooltip::Viewport"), "{generated}");
}
