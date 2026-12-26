use dioxus::prelude::*;
use iconoxus::lucide::{ChevronDown, ChevronLeft, ChevronRight, ChevronUp, Ellipsis};
use monoxus::{Carousel, Pagination};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn carousel_and_pagination_stories_codegen_match_rustc_compiled_golden() {
    // 1. carousel (default)
    let _compiled_carousel: fn() -> Element = || {
        const SLIDES: [(&str, &str, &str); 5] = [
            ("01", "Composable Parts", "Root, Viewport, Content, Item, controls, and indicator tablist."),
            ("02", "Keyboard Navigation", "Arrow keys, Home, and End move across slides smoothly."),
            ("03", "Inert Off-Screen Slides", "Inactive slides set inert and aria-hidden automatically."),
            ("04", "Pointer Drag Support", "Drag along the active axis with threshold snap resolution."),
            ("05", "Imperative API", "Inspect snap progress and scroll programmatically via Carousel::Api."),
        ];
        rsx! {
            Carousel {
                Carousel::Viewport {
                    Carousel::Content {
                        for (idx, (num, title, desc)) in SLIDES.iter().enumerate() {
                            Carousel::Item {
                                index: idx,
                                span { "Slide {num}" }
                                h4 { "{title}" }
                                p { "{desc}" }
                            }
                        }
                    }
                }
                div {
                    div {
                        Carousel::Previous {
                            aria_label: "Previous slide",
                            ChevronLeft { "aria-hidden": "true", }
                        }
                        Carousel::Next {
                            aria_label: "Next slide",
                            ChevronRight { "aria-hidden": "true", }
                        }
                    }
                    Carousel::IndicatorGroup {
                        for idx in 0..SLIDES.len() {
                            Carousel::Indicator {
                                index: idx,
                            }
                        }
                    }
                }
            }
        }
    };
    let expected_carousel = stringify! {
        Carousel {
            Carousel::Viewport {
                Carousel::Content {
                    for (idx, (num, title, desc)) in SLIDES.iter().enumerate() {
                        Carousel::Item {
                            index: idx,
                            span { "Slide {num}" }
                            h4 { "{title}" }
                            p { "{desc}" }
                        }
                    }
                }
            }
            div {
                div {
                    Carousel::Previous {
                        aria_label: "Previous slide",
                        ChevronLeft { "aria-hidden": "true", }
                    }
                    Carousel::Next {
                        aria_label: "Next slide",
                        ChevronRight { "aria-hidden": "true", }
                    }
                }
                Carousel::IndicatorGroup {
                    for idx in 0..SLIDES.len() {
                        Carousel::Indicator {
                            index: idx,
                        }
                    }
                }
            }
        }
    };
    let generated_carousel = render_code_with_controls("carousel", &[], false);
    assert!(generated_carousel.contains("use iconoxus::lucide::{ChevronLeft, ChevronRight};"));
    assert!(generated_carousel.contains("use monoxus::Carousel;"));
    assert!(preamble_of(&generated_carousel).contains("constSLIDES:"));
    assert_eq!(body_of(&generated_carousel), squash(expected_carousel));

    // 2. carousel-vertical
    let _compiled_vertical: fn() -> Element = || {
        const VERTICAL_SLIDES: [(&str, &str, &str); 3] = [
            ("01", "Vertical Axis", "Slides translate along the Y axis with fixed viewport height."),
            ("02", "ArrowUp / ArrowDown", "Vertical orientation maps keyboard controls automatically."),
            ("03", "Synchronized Indicators", "Indicator tablist reflects active slide and orientation."),
        ];
        rsx! {
            Carousel {
                orientation: Carousel::Orientation::Vertical,
                Carousel::Viewport {
                    Carousel::Content {
                        for (idx, (num, title, desc)) in VERTICAL_SLIDES.iter().enumerate() {
                            Carousel::Item {
                                index: idx,
                                span { "Slide {num}" }
                                h4 { "{title}" }
                                p { "{desc}" }
                            }
                        }
                    }
                }
                div {
                    div {
                        Carousel::Previous {
                            aria_label: "Previous slide",
                            ChevronUp { "aria-hidden": "true", }
                        }
                        Carousel::Next {
                            aria_label: "Next slide",
                            ChevronDown { "aria-hidden": "true", }
                        }
                    }
                    Carousel::IndicatorGroup {
                        for idx in 0..VERTICAL_SLIDES.len() {
                            Carousel::Indicator {
                                index: idx,
                            }
                        }
                    }
                }
            }
        }
    };
    let expected_vertical = stringify! {
        Carousel {
            orientation: Carousel::Orientation::Vertical,
            Carousel::Viewport {
                Carousel::Content {
                    for (idx, (num, title, desc)) in VERTICAL_SLIDES.iter().enumerate() {
                        Carousel::Item {
                            index: idx,
                            span { "Slide {num}" }
                            h4 { "{title}" }
                            p { "{desc}" }
                        }
                    }
                }
            }
            div {
                div {
                    Carousel::Previous {
                        aria_label: "Previous slide",
                        ChevronUp { "aria-hidden": "true", }
                    }
                    Carousel::Next {
                        aria_label: "Next slide",
                        ChevronDown { "aria-hidden": "true", }
                    }
                }
                Carousel::IndicatorGroup {
                    for idx in 0..VERTICAL_SLIDES.len() {
                        Carousel::Indicator {
                            index: idx,
                        }
                    }
                }
            }
        }
    };
    let generated_vertical = render_code_with_controls("carousel-vertical", &[], false);
    assert!(generated_vertical.contains("use iconoxus::lucide::{ChevronDown, ChevronUp};"));
    assert!(generated_vertical.contains("use monoxus::Carousel;"));
    assert_eq!(body_of(&generated_vertical), squash(expected_vertical));

    // 3. carousel-autoplay
    let _compiled_autoplay: fn() -> Element = || {
        const AUTOPLAY_SLIDES: [(&str, &str, &str); 3] = [
            ("01", "Controlled Autoplay", "PlayToggle starts and stops automatic slide advancement."),
            ("02", "Pause-Aware Timer", "Hovering or focusing inside the region pauses advancement."),
            ("03", "Seamless Looping", "Enable loop_slides to wrap smoothly from the last slide to the first."),
        ];
        rsx! {
            Carousel {
                opts: Carousel::Options { autoplay: true, interval_ms: 4000, ..Carousel::Options::default() },
                loop_slides: true,
                Carousel::Viewport {
                    Carousel::Content {
                        for (idx, (num, title, desc)) in AUTOPLAY_SLIDES.iter().enumerate() {
                            Carousel::Item {
                                index: idx,
                                span { "Slide {num}" }
                                h4 { "{title}" }
                                p { "{desc}" }
                            }
                        }
                    }
                }
                div {
                    div {
                        Carousel::Previous {
                            aria_label: "Previous slide",
                            ChevronLeft { "aria-hidden": "true", }
                        }
                        Carousel::Next {
                            aria_label: "Next slide",
                            ChevronRight { "aria-hidden": "true", }
                        }
                        Carousel::PlayToggle { "Autoplay" }
                    }
                    Carousel::IndicatorGroup {
                        for idx in 0..AUTOPLAY_SLIDES.len() {
                            Carousel::Indicator {
                                index: idx,
                            }
                        }
                    }
                }
            }
        }
    };
    let expected_autoplay = stringify! {
        Carousel {
            opts: Carousel::Options { autoplay: true, interval_ms: 4000, ..Carousel::Options::default() },
            loop_slides: true,
            Carousel::Viewport {
                Carousel::Content {
                    for (idx, (num, title, desc)) in AUTOPLAY_SLIDES.iter().enumerate() {
                        Carousel::Item {
                            index: idx,
                            span { "Slide {num}" }
                            h4 { "{title}" }
                            p { "{desc}" }
                        }
                    }
                }
            }
            div {
                div {
                    Carousel::Previous {
                        aria_label: "Previous slide",
                        ChevronLeft { "aria-hidden": "true", }
                    }
                    Carousel::Next {
                        aria_label: "Next slide",
                        ChevronRight { "aria-hidden": "true", }
                    }
                    Carousel::PlayToggle { "Autoplay" }
                }
                Carousel::IndicatorGroup {
                    for idx in 0..AUTOPLAY_SLIDES.len() {
                        Carousel::Indicator {
                            index: idx,
                        }
                    }
                }
            }
        }
    };
    let generated_autoplay = render_code_with_controls("carousel-autoplay", &[], false);
    assert!(generated_autoplay.contains("use monoxus::Carousel;"));
    assert_eq!(body_of(&generated_autoplay), squash(expected_autoplay));

    // 4. pagination (default + vertical toggle)
    let default_pagination = golden! {
        Pagination {
            count: 100,
            per_page: 10,
            default_page: 3,
            render_children: move |snap: Pagination::Snapshot| rsx! {
                Pagination::PrevButton { aria_label: "Previous page", ChevronLeft { "aria-hidden": "true" } }
                for item in snap.pages {
                    match item {
                        Pagination::PageItem::Page { value, .. } => rsx! {
                            Pagination::Page { page: Pagination::PageData::new(value) }
                        },
                        Pagination::PageItem::Ellipsis { .. } => rsx! {
                            span { Ellipsis { "aria-hidden": "true" } }
                        },
                    }
                }
                Pagination::NextButton { aria_label: "Next page", ChevronRight { "aria-hidden": "true" } }
            },
        }
    };
    let generated_pagination = render_code_with_controls("pagination", &[], false);
    assert!(generated_pagination.contains("use iconoxus::lucide::{ChevronLeft, ChevronRight, Ellipsis};"));
    assert!(generated_pagination.contains("use monoxus::Pagination;"));
    assert_eq!(body_of(&generated_pagination), squash(default_pagination));

    let vertical_pagination = golden! {
        Pagination {
            count: 100,
            per_page: 10,
            default_page: 3,
            orientation: Pagination::Orientation::Vertical,
            render_children: move |snap: Pagination::Snapshot| rsx! {
                Pagination::PrevButton { aria_label: "Previous page", ChevronLeft { "aria-hidden": "true" } }
                for item in snap.pages {
                    match item {
                        Pagination::PageItem::Page { value, .. } => rsx! {
                            Pagination::Page { page: Pagination::PageData::new(value) }
                        },
                        Pagination::PageItem::Ellipsis { .. } => rsx! {
                            span { Ellipsis { "aria-hidden": "true" } }
                        },
                    }
                }
                Pagination::NextButton { aria_label: "Next page", ChevronRight { "aria-hidden": "true" } }
            },
        }
    };
    let generated_vertical_pag = render_code_with_controls(
        "pagination",
        &[("orientation", ControlValue::Choice("vertical".into()))],
        false,
    );
    assert!(generated_vertical_pag.contains("use monoxus::Pagination;"));
    assert!(!generated_vertical_pag.contains("monoxus::foundation::"));
    assert_eq!(
        body_of(&generated_vertical_pag),
        squash(vertical_pagination)
    );

    // 5. pagination-siblings
    let siblings_pagination = golden! {
        Pagination {
            count: 150,
            per_page: 10,
            sibling_count: 2,
            default_page: 7,
            loop_focus: true,
            render_children: move |snap: Pagination::Snapshot| rsx! {
                Pagination::PrevButton { aria_label: "Previous page", ChevronLeft { "aria-hidden": "true" } }
                for item in snap.pages {
                    match item {
                        Pagination::PageItem::Page { value, .. } => rsx! {
                            Pagination::Page { page: Pagination::PageData::new(value) }
                        },
                        Pagination::PageItem::Ellipsis { .. } => rsx! {
                            span { Ellipsis { "aria-hidden": "true" } }
                        },
                    }
                }
                Pagination::NextButton { aria_label: "Next page", ChevronRight { "aria-hidden": "true" } }
            },
        }
    };
    let generated_siblings = render_code_with_controls("pagination-siblings", &[], false);
    assert_eq!(body_of(&generated_siblings), squash(siblings_pagination));
}
