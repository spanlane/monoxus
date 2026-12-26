use dioxus::prelude::*;
use iconoxus::lucide::Star;
use monoxus::{RatingGroup, Resizable};
use storybooxus::storycore::ControlValue;

use super::{body_of, render_code_with_controls, squash};

#[test]
fn rating_group_and_resizable_stories_codegen_match_rustc_compiled_golden() {
    // 1. rating-group (default + invalid/allow_half toggles)
    let default_rating = golden! {
        RatingGroup {
            default_value: 3.0,
            render_items: move |items: Vec<RatingGroup::ItemData>| rsx! {
                for item in items {
                    RatingGroup::Item {
                        index: item.index,
                        match item.state {
                            RatingGroup::ItemState::Active => rsx! { Star { fill: "currentColor", "aria-hidden": "true" } },
                            RatingGroup::ItemState::Partial => rsx! { Star { fill: "currentColor", "aria-hidden": "true" } },
                            RatingGroup::ItemState::Inactive => rsx! { Star { "aria-hidden": "true" } },
                        }
                    }
                }
            },
        }
    };
    let generated_rating = render_code_with_controls("rating-group", &[], false);
    assert!(generated_rating.contains("use iconoxus::lucide::Star;"));
    assert!(generated_rating.contains("use monoxus::RatingGroup;"));
    assert_eq!(body_of(&generated_rating), squash(default_rating));

    let invalid_rating = render_code_with_controls(
        "rating-group",
        &[
            ("invalid", ControlValue::Boolean(true)),
            ("allow_half", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert!(invalid_rating.contains("invalid: true"));
    assert!(invalid_rating.contains("allow_half: true"));
    assert!(!invalid_rating.contains("Some("));

    // 2. rating-group-half-stars
    let half_rating = golden! {
        RatingGroup {
            default_value: 3.5,
            allow_half: true,
            render_items: move |items: Vec<RatingGroup::ItemData>| rsx! {
                for item in items {
                    RatingGroup::Item {
                        index: item.index,
                        match item.state {
                            RatingGroup::ItemState::Active => rsx! { Star { fill: "currentColor", "aria-hidden": "true" } },
                            RatingGroup::ItemState::Partial => rsx! { Star { fill: "currentColor", "aria-hidden": "true" } },
                            RatingGroup::ItemState::Inactive => rsx! { Star { "aria-hidden": "true" } },
                        }
                    }
                }
            },
        }
    };
    let generated_half = render_code_with_controls("rating-group-half-stars", &[], false);
    assert_eq!(body_of(&generated_half), squash(half_rating));

    // 3. resizable (default nested split)
    let default_resizable = golden! {
        div {
            Resizable {
                Resizable::Panel {
                    default_size: Resizable::Size::Percent(35.0),
                    min_size: Resizable::Size::Percent(20.0),
                    collapsible: true,
                    collapsed_size: Resizable::Size::Percent(0.0),
                    span { "Sidebar" }
                    span { "Drag or press Enter" }
                }
                Resizable::Handle {
                    div {}
                }
                Resizable::Panel {
                    default_size: Resizable::Size::Percent(65.0),
                    min_size: Resizable::Size::Percent(30.0),
                    Resizable {
                        orientation: Resizable::Orientation::Vertical,
                        Resizable::Panel {
                            default_size: Resizable::Size::Percent(30.0),
                            min_size: Resizable::Size::Percent(20.0),
                            span { "Header" }
                        }
                        Resizable::Handle {
                            div {}
                        }
                        Resizable::Panel {
                            default_size: Resizable::Size::Percent(70.0),
                            min_size: Resizable::Size::Percent(30.0),
                            span { "Content" }
                        }
                    }
                }
            }
        }
    };
    let generated_resizable = render_code_with_controls("resizable", &[], false);
    assert!(generated_resizable.contains("use monoxus::Resizable;"));
    assert_eq!(body_of(&generated_resizable), squash(default_resizable));
}
