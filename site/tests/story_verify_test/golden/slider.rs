use dioxus::prelude::*;
use monoxus::Slider;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn slider_codegen_matches_rustc_compiled_golden() {
    // 1. slider (Default)
    let default_slider = golden! {
        Slider {
            default_value: 25.0,
            Slider::Control {
                Slider::Track {
                    Slider::Indicator {}
                    Slider::Thumb {
                        "aria-label": "Volume",
                    }
                }
            }
        }
    };
    let generated_default = render_code_with_controls("slider", &[], false);
    assert!(generated_default.contains("use monoxus::Slider;"));
    assert_eq!(body_of(&generated_default), squash(default_slider));

    // 2. slider-range-slider
    let range_slider = golden! {
        Slider {
            default_value: [25.0, 45.0],
            Slider::Control {
                Slider::Track {
                    Slider::Indicator {}
                    Slider::Thumb {
                        index: 0,
                        "aria-label": "Minimum value",
                    }
                    Slider::Thumb {
                        index: 1,
                        "aria-label": "Maximum value",
                    }
                }
            }
        }
    };
    let generated_range = render_code_with_controls("slider-range-slider", &[], false);
    assert_eq!(body_of(&generated_range), squash(range_slider));

    // 3. slider-steps
    let steps_slider = golden! {
        Slider {
            min: 100.0,
            max: 900.0,
            step: 100.0,
            large_step: 200.0,
            default_value: 400.0,
            Slider::Label {
                "Font weight"
            }
            Slider::Value {}
            Slider::Control {
                Slider::Track {
                    Slider::Indicator {}
                    Slider::Thumb {
                        "aria-label": "Font weight",
                    }
                }
            }
        }
    };
    let generated_steps = render_code_with_controls("slider-steps", &[], false);
    assert_eq!(body_of(&generated_steps), squash(steps_slider));

    // 4. slider-marks
    let _compiled_marks: fn() -> Element = || {
        const MARKS: [f64; 5] = [0.0, 25.0, 50.0, 75.0, 100.0];
        rsx! {
            Slider {
                default_value: 40.0,
                Slider::Control {
                    Slider::Track {
                        Slider::Indicator {}
                        for mark in MARKS {
                            Slider::Mark {
                                value: mark,
                            }
                        }
                        Slider::Thumb {
                            "aria-label": "Progress mark",
                        }
                    }
                }
                div {
                    "aria-hidden": "true",
                    for mark in MARKS {
                        Slider::MarkLabel {
                            value: mark,
                            "{mark}"
                        }
                    }
                }
            }
        }
    };
    let marks_slider = "Slider { default_value: 40.0, Slider::Control { Slider::Track { Slider::Indicator {} for mark in MARKS { Slider::Mark { value: mark, } } Slider::Thumb { \"aria-label\": \"Progress mark\", } } } div { \"aria-hidden\": \"true\", for mark in MARKS { Slider::MarkLabel { value: mark, \"{mark}\" } } } }";
    let generated_marks = render_code_with_controls("slider-marks", &[], false);
    assert!(
        preamble_of(&generated_marks)
            .contains(&squash("const MARKS: [f64; 5] = [0.0, 25.0, 50.0, 75.0, 100.0];"))
    );
    assert_eq!(body_of(&generated_marks), squash(marks_slider));

    // 5. slider-edge-alignment
    let edge_slider = golden! {
        Slider {
            default_value: 25.0,
            thumb_alignment: Slider::ThumbAlignment::Edge,
            Slider::Control {
                Slider::Track {
                    Slider::Indicator {}
                    Slider::Thumb {
                        "aria-label": "Volume",
                    }
                }
            }
        }
    };
    let generated_edge = render_code_with_controls("slider-edge-alignment", &[], false);
    assert_eq!(body_of(&generated_edge), squash(edge_slider));

    // 6. slider-vertical
    let vertical_slider = golden! {
        Slider {
            orientation: Slider::Orientation::Vertical,
            default_value: 35.0,
            Slider::Control {
                Slider::Track {
                    Slider::Indicator {}
                    Slider::Thumb {
                        "aria-label": "Volume",
                    }
                }
            }
        }
    };
    let generated_vertical = render_code_with_controls("slider-vertical", &[], false);
    assert_eq!(body_of(&generated_vertical), squash(vertical_slider));
}
