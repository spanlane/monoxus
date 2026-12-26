use dioxus::prelude::*;
use iconoxus::lucide::X;
use monoxus::Drawer;
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn drawer_codegen_matches_rustc_compiled_golden() {
    // 5. drawer (Default — Hero + Position)
    let default_drawer = golden! {
        Drawer {
            direction: Drawer::Direction::Right,
            modal: Drawer::Mode::NonModal,
            dismissible: false,
            disable_pointer_dismissal: true,
            Drawer::Trigger {
                "Open Drawer"
            }
            Drawer::Portal {
                Drawer::Viewport {
                    Drawer::Popup {
                        Drawer::Content {
                            Drawer::Title {
                                "Settings"
                            }
                            Drawer::Description {
                                "You are all caught up. Swipe along the drawer edge or press Escape to dismiss."
                            }
                            Drawer::Close {
                                "Close"
                            }
                            Drawer::Close {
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
    let generated = render_code_with_controls(
        "drawer",
        &[
            ("direction", ControlValue::Choice(String::from("right"))),
            ("modal", ControlValue::Choice(String::from("non-modal"))),
            ("dismissible", ControlValue::Boolean(false)),
            ("disable_pointer_dismissal", ControlValue::Boolean(true)),
            ("title", ControlValue::Text(String::from("Settings"))),
        ],
        false,
    );
    assert!(
        generated.starts_with("use monoxus::Drawer;\nuse iconoxus::lucide::X;\n\nrsx! {"),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default_drawer));
    assert!(render_code_with_controls("drawer", &[], false).contains("Drawer::Backdrop {}"));

    // 6. drawer-detached
    let _compiled_detached: fn() -> Element = || {
        let handle = Drawer::use_handle::<String>();
        let active_payload = handle.payload().unwrap_or_else(|| String::from("Details"));
        rsx! {
            div {
                Drawer::Trigger {
                    handle: handle.clone(),
                    payload: Drawer::Payload::new_eq(String::from("Invite teammates")),
                    "Invite teammates"
                }
                Drawer::Trigger {
                    handle: handle.clone(),
                    payload: Drawer::Payload::new_eq(String::from("Billing summary")),
                    "Billing summary"
                }
                Drawer {
                    handle: handle.clone(),
                    Drawer::Portal {
                        Drawer::Backdrop {}
                        Drawer::Viewport {
                            Drawer::Popup {
                                Drawer::Content {
                                    Drawer::Title {
                                        "{active_payload}"
                                    }
                                    Drawer::Description {
                                        "Opened via a detached Drawer::Trigger carrying a typed OverlayPayload."
                                    }
                                    Drawer::Close {
                                        "Done"
                                    }
                                    Drawer::Close {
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
            }
        }
    };
    let pre_golden = stringify!(
        let handle = Drawer::use_handle::<String>();
        let active_payload = handle.payload().unwrap_or_else(|| String::from("Details"));
    );
    let rsx_golden = stringify!(
        div {
            Drawer::Trigger {
                handle: handle.clone(),
                payload: Drawer::Payload::new_eq(String::from("Invite teammates")),
                "Invite teammates"
            }
            Drawer::Trigger {
                handle: handle.clone(),
                payload: Drawer::Payload::new_eq(String::from("Billing summary")),
                "Billing summary"
            }
            Drawer {
                handle: handle.clone(),
                Drawer::Portal {
                    Drawer::Backdrop {}
                    Drawer::Viewport {
                        Drawer::Popup {
                            Drawer::Content {
                                Drawer::Title {
                                    "{active_payload}"
                                }
                                Drawer::Description {
                                    "Opened via a detached Drawer::Trigger carrying a typed OverlayPayload."
                                }
                                Drawer::Close {
                                    "Done"
                                }
                                Drawer::Close {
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
        }
    );
    let generated = render_code_with_controls("drawer-detached", &[], false);
    assert!(
        generated.starts_with(
            "use monoxus::Drawer;\nuse iconoxus::lucide::X;\n\nlet handle = Drawer::use_handle::<String>();\nlet active_payload = handle.payload().unwrap_or_else(|| String::from(\"Details\"));\n\nrsx! {"
        ),
        "{generated}"
    );
    assert_eq!(preamble_of(&generated), squash(pre_golden));
    assert_eq!(body_of(&generated), squash(rsx_golden));

    // 7. drawer-indent
    let indent = golden! {
        Drawer::Provider {
            div {
                id: "drawer-indent-stage",
                Drawer::IndentBackground {}
                Drawer::Indent {
                    Drawer {
                        modal: Drawer::Mode::NonModal,
                        Drawer::Trigger {
                            "Open Drawer"
                        }
                        Drawer::Portal {
                            container: Drawer::PortalHost::named("drawer-indent-stage"),
                            Drawer::Backdrop {}
                            Drawer::Viewport {
                                Drawer::Popup {
                                    Drawer::Content {
                                        Drawer::Title {
                                            "Notifications"
                                        }
                                        Drawer::Description {
                                            "The background surface scales and rounds continuously with --drawer-swipe-progress."
                                        }
                                        Drawer::Close {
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
    let generated = render_code_with_controls("drawer-indent", &[], false);
    assert!(
        generated.starts_with(
            "use monoxus::Drawer;\n\nrsx! {"
        ),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(indent));

    // 8. drawer-nested (3-level Account -> Security -> Advanced)
    let nested = golden! {
        Drawer {
            Drawer::Trigger {
                "Open drawer stack"
            }
            Drawer::Portal {
                Drawer::Backdrop {}
                Drawer::Viewport {
                    Drawer::Popup {
                        Drawer::Content {
                            Drawer::Title {
                                "Account"
                            }
                            Drawer::Description {
                                "Nested drawers stack with variable heights while each drawer remains independently focus managed."
                            }
                            Drawer {
                                Drawer::Trigger {
                                    "Security settings"
                                }
                                Drawer::Portal {
                                    Drawer::Viewport {
                                        Drawer::Popup {
                                            Drawer::Content {
                                                Drawer::Title {
                                                    "Security"
                                                }
                                                Drawer::Description {
                                                    "Review sign-in activity and update your security preferences."
                                                }
                                                ul {
                                                    li { "Passkeys enabled" }
                                                    li { "2FA via authenticator app" }
                                                    li { "3 signed-in devices" }
                                                }
                                                Drawer {
                                                    Drawer::Trigger {
                                                        "Advanced options"
                                                    }
                                                    Drawer::Portal {
                                                        Drawer::Viewport {
                                                            Drawer::Popup {
                                                                Drawer::Content {
                                                                    Drawer::Title {
                                                                        "Advanced"
                                                                    }
                                                                    Drawer::Description {
                                                                        "This drawer is taller to demonstrate variable-height stacking."
                                                                    }
                                                                    div {
                                                                        label { r#for: "drawer-nested-device-name", "Device name" }
                                                                        input { id: "drawer-nested-device-name", initial_value: "Personal laptop", }
                                                                    }
                                                                    div {
                                                                        label { r#for: "drawer-nested-notes", "Notes" }
                                                                        textarea {
                                                                            id: "drawer-nested-notes",
                                                                            rows: 3,
                                                                            initial_value: "Rotate recovery codes and revoke older sessions.",
                                                                        }
                                                                    }
                                                                    Drawer::Close {
                                                                        "Done"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                Drawer::Close {
                                                    "Close"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Drawer::Close {
                                "Close"
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("drawer-nested", &[], false);
    assert_eq!(body_of(&generated), squash(nested));
    assert!(!generated.contains("NestedRoot"));

    // 9. drawer-non-modal
    let non_modal = golden! {
        Drawer {
            swipe_direction: Drawer::SwipeDirection::Right,
            modal: Drawer::Mode::NonModal,
            disable_pointer_dismissal: true,
            Drawer::Trigger {
                "Open non-modal drawer"
            }
            Drawer::Portal {
                Drawer::Viewport {
                    Drawer::Popup {
                        Drawer::Content {
                            Drawer::Title {
                                "Non-modal drawer"
                            }
                            Drawer::Description {
                                "This drawer does not trap focus and ignores outside clicks. Use the close button or swipe right to dismiss."
                            }
                            Drawer::Close {
                                "Close"
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("drawer-non-modal", &[], false);
    assert_eq!(body_of(&generated), squash(non_modal));

    // 10. drawer-snap-points
    let snap = golden! {
        Drawer {
            snap_points: vec![Drawer::SnapPoint::Rem(31.0), Drawer::SnapPoint::Fraction(1.0)],
            snap_to_sequential_points: true,
            modal_above: Drawer::SnapPoint::Rem(31.0),
            Drawer::Trigger {
                "Open snap drawer"
            }
            Drawer::Portal {
                Drawer::Backdrop {}
                Drawer::Viewport {
                    Drawer::Popup {
                        div {
                            Drawer::SwipeHandle {
                                interactive: true,
                                "aria-label": "Cycle drawer snap point",
                            }
                            Drawer::Title {
                                "Snap points"
                            }
                        }
                        Drawer::Content {
                            div {
                                Drawer::Description {
                                    "Drag the sheet to snap between a compact peek and a near full-height view."
                                }
                                Drawer::Close {
                                    "Close"
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls(
        "drawer-snap-points",
        &[
            ("snap_to_sequential_points", ControlValue::Boolean(true)),
            ("modal_above", ControlValue::Choice(String::from("peek"))),
        ],
        false,
    );
    assert_eq!(body_of(&generated), squash(snap));
    let snap_with_defaults = render_code_with_controls("drawer-snap-points", &[], true);
    assert!(
        snap_with_defaults.contains("snap_to_sequential_points: false,"),
        "{snap_with_defaults}"
    );
    assert!(
        snap_with_defaults.contains("modal_above: None,"),
        "{snap_with_defaults}"
    );

    // 11. drawer-swipe-area
    let swipe = golden! {
        div {
            id: "drawer-swipe-area-stage",
            Drawer {
                swipe_direction: Drawer::SwipeDirection::Right,
                modal: Drawer::Mode::NonModal,
                Drawer::SwipeArea {
                    swipe_direction: Drawer::SwipeDirection::Left,
                    disabled: true,
                }
                Drawer::Portal {
                    container: Drawer::PortalHost::named("drawer-swipe-area-stage"),
                    Drawer::Backdrop {}
                    Drawer::Viewport {
                        Drawer::Popup {
                            Drawer::Content {
                                Drawer::Title {
                                    "Library"
                                }
                                Drawer::Description {
                                    "Swipe from the edge zone to pull this drawer open, or swipe back to dismiss."
                                }
                                Drawer::Close {
                                    "Close"
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls(
        "drawer-swipe-area",
        &[
            ("swipe_direction", ControlValue::Choice(String::from("right"))),
            ("swipe_disabled", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert_eq!(body_of(&generated), squash(swipe));

    // 12. drawer-virtual-keyboard
    let _compiled_vkb: fn() -> Element = || {
        const FIELDS: [(&str, &str, &str); 2] = [
            ("Name", "text", "Ada Lovelace"),
            ("Phone", "tel", "+1 (555) 014-8921"),
        ];
        rsx! {
            Drawer {
                Drawer::Trigger {
                    "Open keyboard-aware drawer"
                }
                Drawer::VirtualKeyboardProvider {
                    Drawer::Portal {
                        Drawer::Backdrop {}
                        Drawer::Viewport {
                            Drawer::Popup {
                                div {
                                    Drawer::SwipeHandle {}
                                    div {
                                        Drawer::Close { "Cancel" }
                                        Drawer::Title { "Delivery details" }
                                        Drawer::Close { "Save" }
                                    }
                                }
                                Drawer::Content {
                                    div {
                                        Drawer::Description {
                                            "Focus any field to lift the sticky footer above --drawer-keyboard-inset on touch viewports."
                                        }
                                        for (label_text, input_type, placeholder) in FIELDS {
                                            label {
                                                span { "{label_text}" }
                                                input {
                                                    r#type: input_type,
                                                    placeholder: placeholder,
                                                }
                                            }
                                        }
                                        label {
                                            span { "Instructions" }
                                            textarea {
                                                placeholder: "Gate code, drop-off spot, or anything else the driver should know",
                                            }
                                        }
                                    }
                                }
                                div {
                                    div {
                                        label {
                                            span { "Delivery note" }
                                            input {
                                                r#type: "text",
                                                placeholder: "Add a note for the driver",
                                            }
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
    let vkb = "Drawer { Drawer::Trigger { \"Open keyboard-aware drawer\" } Drawer::VirtualKeyboardProvider { Drawer::Portal { Drawer::Backdrop {} Drawer::Viewport { Drawer::Popup { div { Drawer::SwipeHandle {} div { Drawer::Close { \"Cancel\" } Drawer::Title { \"Delivery details\" } Drawer::Close { \"Save\" } } } Drawer::Content { div { Drawer::Description { \"Focus any field to lift the sticky footer above --drawer-keyboard-inset on touch viewports.\" } for (label_text, input_type, placeholder) in FIELDS { label { span { \"{label_text}\" } input { r#type: input_type, placeholder: placeholder, } } } label { span { \"Instructions\" } textarea { placeholder: \"Gate code, drop-off spot, or anything else the driver should know\", } } } } div { div { label { span { \"Delivery note\" } input { r#type: \"text\", placeholder: \"Add a note for the driver\", } } } } } } } } }";
    let generated = render_code_with_controls("drawer-virtual-keyboard", &[], false);
    assert!(generated.contains("const FIELDS:"), "{generated}");
    assert_eq!(body_of(&generated), squash(vkb));
}
