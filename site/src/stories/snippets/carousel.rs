use iconoxus::lucide::{ChevronLeft, ChevronRight};
use monoxus::Carousel;

const SLIDES: [(&str, &str, &str); 5] = [
    (
        "01",
        "Composable Parts",
        "Root, Viewport, Content, Item, controls, and indicator tablist.",
    ),
    (
        "02",
        "Keyboard Navigation",
        "Arrow keys, Home, and End move across slides smoothly.",
    ),
    (
        "03",
        "Inert Off-Screen Slides",
        "Inactive slides set inert and aria-hidden automatically.",
    ),
    (
        "04",
        "Pointer Drag Support",
        "Drag along the active axis with threshold snap resolution.",
    ),
    (
        "05",
        "Imperative API",
        "Inspect snap progress and scroll programmatically via Carousel::Api.",
    ),
];

rsx! {
    Carousel {
        Carousel::Viewport {
            Carousel::Content {
                for (idx, (num, title, desc)) in SLIDES.iter().enumerate() {
                    Carousel::Item {
                        index: idx,
                        span {
                            "Slide {num}"
                        }
                        h4 {
                            "{title}"
                        }
                        p {
                            "{desc}"
                        }
                    }
                }
            }
        }
        div {
            div {
                Carousel::Previous {
                    aria_label: "Previous slide",
                    ChevronLeft {
                        "aria-hidden": "true",
                    }
                }
                Carousel::Next {
                    aria_label: "Next slide",
                    ChevronRight {
                        "aria-hidden": "true",
                    }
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