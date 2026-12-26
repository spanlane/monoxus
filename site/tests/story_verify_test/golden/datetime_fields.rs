use dioxus::prelude::*;
use monoxus::{DateField, DateRangeField, TimeField, TimeRangeField};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn datetime_field_stories_codegen_match_rustc_compiled_golden() {
    // 1. date-field (default)
    let _compiled_date_field: fn() -> Element = || {
        rsx! {
            DateField {
                default_value: DateField::Date::from_ymd_clamped(2026, 5, 14),
                div {
                    DateField::Label { "Birthday" }
                    DateField::Input {
                        render_children: move |segments: Vec<DateField::SegmentItem>| rsx! {
                            for seg in segments {
                                DateField::Segment {
                                    part: seg.kind(),
                                    index: seg.index,
                                }
                            }
                        },
                    }
                }
            }
        }
    };
    let expected_df = stringify! {
        DateField {
            default_value: DateField::Date::from_ymd_clamped(2026, 5, 14),
            div {
                DateField::Label { "Birthday" }
                DateField::Input {
                    render_children: move |segments: Vec<DateField::SegmentItem>| rsx! {
                        for seg in segments {
                            DateField::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
            }
        }
    };
    let gen_df = render_code_with_controls("date-field", &[], false);
    assert!(gen_df.contains("use monoxus::DateField;"));
    assert!(!gen_df.contains("monoxus::foundation::"));
    assert_eq!(preamble_of(&gen_df), "");
    assert_eq!(body_of(&gen_df), squash(expected_df));

    let gen_df_sec = render_code_with_controls(
        "date-field",
        &[
            ("granularity", ControlValue::Choice("second".into())),
            ("hour_cycle", ControlValue::Choice("h24".into())),
        ],
        false,
    );
    assert!(gen_df_sec.contains("granularity: DateField::Granularity::Second"));
    assert!(gen_df_sec.contains("hour_cycle: DateField::HourCycle::H24"));

    // 2. date-field-validation
    let expected_df_val = stringify! {
        DateField {
            default_value: DateField::Date::from_ymd_clamped(2026, 5, 14),
            min_value: DateField::Date::from_ymd_clamped(2026, 5, 4),
            max_value: DateField::Date::from_ymd_clamped(2026, 5, 25),
            div {
                DateField::Label { "Event date" }
                DateField::Input {
                    render_children: move |segments: Vec<DateField::SegmentItem>| rsx! {
                        for seg in segments {
                            DateField::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
                p { "Allowed: May 4, 2026 – May 25, 2026" }
            }
        }
    };
    let gen_df_val = render_code_with_controls("date-field-validation", &[], false);
    assert_eq!(preamble_of(&gen_df_val), "");
    assert_eq!(body_of(&gen_df_val), squash(expected_df_val));

    // 3. time-field (default)
    let _compiled_time_field: fn() -> Element = || {
        rsx! {
            TimeField {
                default_value: TimeField::Time::from_hms_clamped(9, 30, 0),
                div {
                    TimeField::Label { "Appointment time" }
                    TimeField::Input {
                        render_children: move |segments: Vec<TimeField::SegmentItem>| rsx! {
                            for seg in segments {
                                TimeField::Segment {
                                    part: seg.kind(),
                                    index: seg.index,
                                }
                            }
                        },
                    }
                }
            }
        }
    };
    let expected_tf = stringify! {
        TimeField {
            default_value: TimeField::Time::from_hms_clamped(9, 30, 0),
            div {
                TimeField::Label { "Appointment time" }
                TimeField::Input {
                    render_children: move |segments: Vec<TimeField::SegmentItem>| rsx! {
                        for seg in segments {
                            TimeField::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
            }
        }
    };
    let gen_tf = render_code_with_controls("time-field", &[], false);
    assert!(gen_tf.contains("use monoxus::TimeField;"));
    assert!(!gen_tf.contains("monoxus::foundation::"));
    assert_eq!(preamble_of(&gen_tf), "");
    assert_eq!(body_of(&gen_tf), squash(expected_tf));

    // 4. time-field-validation
    let expected_tf_val = stringify! {
        TimeField {
            default_value: TimeField::Time::from_hms_clamped(9, 30, 0),
            min_value: TimeField::Time::from_hms_clamped(9, 0, 0),
            max_value: TimeField::Time::from_hms_clamped(17, 0, 0),
            div {
                TimeField::Label { "Business hours" }
                TimeField::Input {
                    render_children: move |segments: Vec<TimeField::SegmentItem>| rsx! {
                        for seg in segments {
                            TimeField::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
                p { "Allowed: 09:00 AM – 05:00 PM" }
            }
        }
    };
    let gen_tf_val = render_code_with_controls("time-field-validation", &[], false);
    assert_eq!(preamble_of(&gen_tf_val), "");
    assert_eq!(body_of(&gen_tf_val), squash(expected_tf_val));

    // 5. date-range-field
    let _compiled_drf: fn() -> Element = || {
        rsx! {
            DateRangeField {
                default_value: DateRangeField::DateValueRange::between(
                    DateRangeField::Date::from_ymd_clamped(2026, 5, 10),
                    DateRangeField::Date::from_ymd_clamped(2026, 5, 16),
                ),
                DateRangeField::Label { "Hotel dates" }
                div {
                    DateRangeField::Input {
                        kind: DateRangeField::InputKind::Start,
                        render_children: move |segments: Vec<DateRangeField::SegmentItem>| rsx! {
                            for seg in segments {
                                DateRangeField::Segment {
                                    part: seg.kind(),
                                    index: seg.index,
                                }
                            }
                        },
                    }
                    span { "aria-hidden": "true", "–" }
                    DateRangeField::Input {
                        kind: DateRangeField::InputKind::End,
                        render_children: move |segments: Vec<DateRangeField::SegmentItem>| rsx! {
                            for seg in segments {
                                DateRangeField::Segment {
                                    part: seg.kind(),
                                    index: seg.index,
                                }
                            }
                        },
                    }
                }
            }
        }
    };
    let expected_drf = stringify! {
        DateRangeField {
            default_value: DateRangeField::DateValueRange::between(
                DateRangeField::Date::from_ymd_clamped(2026, 5, 10),
                DateRangeField::Date::from_ymd_clamped(2026, 5, 16),
            ),
            DateRangeField::Label { "Hotel dates" }
            div {
                DateRangeField::Input {
                    kind: DateRangeField::InputKind::Start,
                    render_children: move |segments: Vec<DateRangeField::SegmentItem>| rsx! {
                        for seg in segments {
                            DateRangeField::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
                span { "aria-hidden": "true", "–" }
                DateRangeField::Input {
                    kind: DateRangeField::InputKind::End,
                    render_children: move |segments: Vec<DateRangeField::SegmentItem>| rsx! {
                        for seg in segments {
                            DateRangeField::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
            }
        }
    };
    let gen_drf = render_code_with_controls("date-range-field", &[], false);
    assert!(gen_drf.contains("use monoxus::DateRangeField;"));
    assert!(!gen_drf.contains("monoxus::foundation::"));
    assert_eq!(preamble_of(&gen_drf), "");
    assert_eq!(body_of(&gen_drf), squash(expected_drf));

    // 6. time-range-field
    let _compiled_trf: fn() -> Element = || {
        rsx! {
            TimeRangeField {
                default_value: TimeRangeField::TimeRange::between(
                    TimeRangeField::Time::from_hms_clamped(9, 0, 0),
                    TimeRangeField::Time::from_hms_clamped(17, 30, 0),
                ),
                TimeRangeField::Label { "Business hours" }
                div {
                    TimeRangeField::Input {
                        kind: TimeRangeField::InputKind::Start,
                        render_children: move |segments: Vec<TimeRangeField::SegmentItem>| rsx! {
                            for seg in segments {
                                TimeRangeField::Segment {
                                    part: seg.kind(),
                                    index: seg.index,
                                }
                            }
                        },
                    }
                    span { "aria-hidden": "true", "to" }
                    TimeRangeField::Input {
                        kind: TimeRangeField::InputKind::End,
                        render_children: move |segments: Vec<TimeRangeField::SegmentItem>| rsx! {
                            for seg in segments {
                                TimeRangeField::Segment {
                                    part: seg.kind(),
                                    index: seg.index,
                                }
                            }
                        },
                    }
                }
            }
        }
    };
    let expected_trf = stringify! {
        TimeRangeField {
            default_value: TimeRangeField::TimeRange::between(
                TimeRangeField::Time::from_hms_clamped(9, 0, 0),
                TimeRangeField::Time::from_hms_clamped(17, 30, 0),
            ),
            TimeRangeField::Label { "Business hours" }
            div {
                TimeRangeField::Input {
                    kind: TimeRangeField::InputKind::Start,
                    render_children: move |segments: Vec<TimeRangeField::SegmentItem>| rsx! {
                        for seg in segments {
                            TimeRangeField::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
                span { "aria-hidden": "true", "to" }
                TimeRangeField::Input {
                    kind: TimeRangeField::InputKind::End,
                    render_children: move |segments: Vec<TimeRangeField::SegmentItem>| rsx! {
                        for seg in segments {
                            TimeRangeField::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
            }
        }
    };
    let gen_trf = render_code_with_controls("time-range-field", &[], false);
    assert!(gen_trf.contains("use monoxus::TimeRangeField;"));
    assert!(!gen_trf.contains("monoxus::foundation::"));
    assert_eq!(preamble_of(&gen_trf), "");
    assert_eq!(body_of(&gen_trf), squash(expected_trf));
}
