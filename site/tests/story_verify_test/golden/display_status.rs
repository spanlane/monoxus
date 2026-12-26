use dioxus::prelude::*;
use iconoxus::lucide::{Search, Star};
use monoxus::{
    AccessibleIcon, AspectRatio, Avatar, Button, Meter, Progress, Separator, VisuallyHidden,
};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn display_and_status_codegen_match_rustc_compiled_golden() {
    // 1. avatar
    let default_avatar = golden! {
        div {
            Avatar {
                Avatar::Image {
                    src: "/assets/monoxus-avatar.svg",
                    alt: "User avatar",
                    width: "48",
                    height: "48",
                }
                Avatar::Fallback {
                    delay: 600,
                    "LT"
                }
            }
            Avatar {
                "LT"
            }
        }
    };
    let generated_avatar = render_code_with_controls("avatar", &[], false);
    assert!(generated_avatar.contains("use monoxus::Avatar;"));
    assert_eq!(body_of(&generated_avatar), squash(default_avatar));

    // 2. meter
    let default_meter = golden! {
        Meter {
            value: 24.0,
            Meter::Label {
                "Storage Used"
            }
            Meter::Value {}
            Meter::Track {
                Meter::Indicator {}
            }
        }
    };
    let generated_meter = render_code_with_controls("meter", &[], false);
    assert!(generated_meter.contains("use monoxus::Meter;"));
    assert_eq!(body_of(&generated_meter), squash(default_meter));

    // 3. progress (determinate default + indeterminate toggle)
    let default_progress = golden! {
        Progress {
            value: 20.0,
            Progress::Label {
                "Export data"
            }
            Progress::Value {}
            Progress::Track {
                Progress::Indicator {}
            }
        }
    };
    let generated_progress = render_code_with_controls("progress", &[], false);
    assert!(generated_progress.contains("use monoxus::Progress;"));
    assert_eq!(body_of(&generated_progress), squash(default_progress));

    let indeterminate_progress = golden! {
        Progress {
            Progress::Label {
                "Export data"
            }
            Progress::Value {}
            Progress::Track {
                Progress::Indicator {}
            }
        }
    };
    let generated_indet = render_code_with_controls(
        "progress",
        &[("indeterminate", ControlValue::Boolean(true))],
        false,
    );
    assert_eq!(body_of(&generated_indet), squash(indeterminate_progress));

    // 4. separator
    let (pre_separator, default_separator) = {
        const PRIMARY_LINKS: [(&str, &str); 4] = [
            ("#home", "Home"),
            ("#pricing", "Pricing"),
            ("#blog", "Blog"),
            ("#support", "Support"),
        ];
        const ACCOUNT_LINKS: [(&str, &str); 2] = [
            ("#login", "Log in"),
            ("#signup", "Sign up"),
        ];
        let _compiled: fn() -> Element = || {
            rsx! {
                nav {
                    "aria-label": "Primary navigation",
                    for (href, label) in PRIMARY_LINKS {
                        a {
                            href: href,
                            "{label}"
                        }
                    }
                    Separator {
                        orientation: Separator::Orientation::Vertical,
                    }
                    for (href, label) in ACCOUNT_LINKS {
                        a {
                            href: href,
                            "{label}"
                        }
                    }
                }
            }
        };
        (
            stringify!(
                const PRIMARY_LINKS: [(&str, &str); 4] = [
                    ("#home", "Home"),
                    ("#pricing", "Pricing"),
                    ("#blog", "Blog"),
                    ("#support", "Support"),
                ];
                const ACCOUNT_LINKS: [(&str, &str); 2] = [
                    ("#login", "Log in"),
                    ("#signup", "Sign up"),
                ];
            ),
            stringify!(
                nav {
                    "aria-label": "Primary navigation",
                    for (href, label) in PRIMARY_LINKS {
                        a {
                            href: href,
                            "{label}"
                        }
                    }
                    Separator {
                        orientation: Separator::Orientation::Vertical,
                    }
                    for (href, label) in ACCOUNT_LINKS {
                        a {
                            href: href,
                            "{label}"
                        }
                    }
                }
            ),
        )
    };
    let generated_separator = render_code_with_controls("separator", &[], false);
    assert!(generated_separator.contains("use monoxus::Separator;"));
    assert_eq!(preamble_of(&generated_separator), squash(pre_separator));
    assert_eq!(body_of(&generated_separator), squash(default_separator));

    // 5. accessible-icon
    let default_accessible_icon = golden! {
        Button {
            AccessibleIcon {
                label: "Search",
                child: move |props: Vec<Attribute>| rsx! { Search { attributes: props } },
            }
        }
    };
    let generated_accessible_icon = render_code_with_controls("accessible-icon", &[], false);
    assert!(generated_accessible_icon.contains("use iconoxus::lucide::Search;"));
    assert!(generated_accessible_icon.contains("use monoxus::{AccessibleIcon, Button};"));
    assert_eq!(
        body_of(&generated_accessible_icon),
        squash(default_accessible_icon)
    );

    // 6. aspect-ratio (16:9 default + 1:1 square variant)
    let default_aspect_ratio = golden! {
        div {
            AspectRatio {
                ratio: 16.0 / 9.0,
                div {
                    span { "16:9" }
                    span { "Fixed aspect ratio frame" }
                }
            }
        }
    };
    let generated_aspect_ratio = render_code_with_controls("aspect-ratio", &[], false);
    assert!(generated_aspect_ratio.contains("use monoxus::AspectRatio;"));
    assert_eq!(
        body_of(&generated_aspect_ratio),
        squash(default_aspect_ratio)
    );

    let square_aspect_ratio = golden! {
        div {
            AspectRatio {
                div {
                    span { "1:1" }
                    span { "Square media frame" }
                }
            }
        }
    };
    let generated_aspect_square = render_code_with_controls("aspect-ratio-square", &[], false);
    assert!(generated_aspect_square.contains("use monoxus::AspectRatio;"));
    assert_eq!(
        body_of(&generated_aspect_square),
        squash(square_aspect_ratio)
    );

    // 7. visually-hidden
    let default_visually_hidden = golden! {
        button {
            r#type: "button",
            Star { "aria-hidden": "true", }
            VisuallyHidden { "Add to bookmarks" }
        }
    };
    let generated_visually_hidden = render_code_with_controls("visually-hidden", &[], false);
    assert!(generated_visually_hidden.contains("use iconoxus::lucide::Star;"));
    assert!(generated_visually_hidden.contains("use monoxus::VisuallyHidden;"));
    assert_eq!(
        body_of(&generated_visually_hidden),
        squash(default_visually_hidden)
    );
}
