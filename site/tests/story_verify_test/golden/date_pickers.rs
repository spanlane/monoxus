use dioxus::prelude::*;
use iconoxus::lucide::{Calendar as CalendarIcon, ChevronLeft, ChevronRight};
use monoxus::{DatePicker, DateRangePicker};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn date_picker_and_date_range_picker_stories_codegen_match_rustc_compiled_golden() {
    // 1. date-picker (default)
    let _compiled_dp: fn() -> Element = || {
        rsx! {
            DatePicker {
                default_value: DatePicker::Date::from_ymd_clamped(2026, 5, 14),
                weekday_format: DatePicker::WeekdayFormat::Short,
                fixed_weeks: true,
                div {
                    DatePicker::Label { "Birthday" }
                    div {
                        DatePicker::Input {
                            render_children: move |segments: Vec<DatePicker::SegmentItem>| rsx! {
                                for seg in segments {
                                    DatePicker::Segment {
                                        part: seg.kind(),
                                        index: seg.index,
                                    }
                                }
                            },
                        }
                        DatePicker::Trigger {
                            aria_label: "Open calendar",
                            CalendarIcon { "aria-hidden": "true", }
                        }
                    }
                }
                DatePicker::Portal {
                    DatePicker::Content {
                        side_offset: 6.0,
                        DatePicker::Calendar {
                            render_children: move |snap: DatePicker::Snapshot| rsx! {
                                DatePicker::Header {
                                    DatePicker::PrevButton { ChevronLeft { "aria-hidden": "true" } }
                                    DatePicker::Heading {}
                                    DatePicker::NextButton { ChevronRight { "aria-hidden": "true" } }
                                }
                                for (month_idx, month) in snap.months.iter().enumerate() {
                                    DatePicker::Grid {
                                        month_idx,
                                        DatePicker::GridHead {
                                            DatePicker::GridRow {
                                                for weekday in &snap.weekdays {
                                                    DatePicker::HeadCell { "{weekday}" }
                                                }
                                            }
                                        }
                                        DatePicker::GridBody {
                                            for week in &month.weeks {
                                                DatePicker::GridRow {
                                                    for date in week {
                                                        DatePicker::Cell {
                                                            date: *date,
                                                            month: month.value,
                                                            DatePicker::Day {}
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                        }
                    }
                }
            }
        }
    };
    let expected_dp = stringify! {
        DatePicker {
            default_value: DatePicker::Date::from_ymd_clamped(2026, 5, 14),
            weekday_format: DatePicker::WeekdayFormat::Short,
            fixed_weeks: true,
            div {
                DatePicker::Label { "Birthday" }
                div {
                    DatePicker::Input {
                        render_children: move |segments: Vec<DatePicker::SegmentItem>| rsx! {
                            for seg in segments {
                                DatePicker::Segment {
                                    part: seg.kind(),
                                    index: seg.index,
                                }
                            }
                        },
                    }
                    DatePicker::Trigger {
                        aria_label: "Open calendar",
                        CalendarIcon { "aria-hidden": "true", }
                    }
                }
            }
            DatePicker::Portal {
                DatePicker::Content {
                    side_offset: 6.0,
                    DatePicker::Calendar {
                        render_children: move |snap: DatePicker::Snapshot| rsx! {
                            DatePicker::Header {
                                DatePicker::PrevButton { ChevronLeft { "aria-hidden": "true" } }
                                DatePicker::Heading {}
                                DatePicker::NextButton { ChevronRight { "aria-hidden": "true" } }
                            }
                            for (month_idx, month) in snap.months.iter().enumerate() {
                                DatePicker::Grid {
                                    month_idx,
                                    DatePicker::GridHead {
                                        DatePicker::GridRow {
                                            for weekday in &snap.weekdays {
                                                DatePicker::HeadCell { "{weekday}" }
                                            }
                                        }
                                    }
                                    DatePicker::GridBody {
                                        for week in &month.weeks {
                                            DatePicker::GridRow {
                                                for date in week {
                                                    DatePicker::Cell {
                                                        date: *date,
                                                        month: month.value,
                                                        DatePicker::Day {}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                    }
                }
            }
        }
    };
    let gen_dp = render_code_with_controls("date-picker", &[], false);
    assert!(gen_dp.contains("use monoxus::DatePicker;"));
    assert!(!gen_dp.contains("monoxus::foundation::"));
    assert_eq!(preamble_of(&gen_dp), "");
    assert_eq!(body_of(&gen_dp), squash(expected_dp));

    let gen_dp_top = render_code_with_controls(
        "date-picker",
        &[
            ("side", ControlValue::Choice("top".into())),
            ("align", ControlValue::Choice("start".into())),
        ],
        false,
    );
    assert!(gen_dp_top.contains("side: DatePicker::Side::Top"));
    assert!(gen_dp_top.contains("align: DatePicker::Align::Start"));

    // 2. date-range-picker (default)
    let _compiled_drp: fn() -> Element = || {
        rsx! {
            DateRangePicker {
                default_value: DateRangePicker::DateValueRange::between(
                    DateRangePicker::Date::from_ymd_clamped(2026, 5, 10),
                    DateRangePicker::Date::from_ymd_clamped(2026, 5, 16),
                ),
                weekday_format: DateRangePicker::WeekdayFormat::Short,
                fixed_weeks: true,
                DateRangePicker::Label { "Rental days" }
                div {
                    DateRangePicker::Input {
                        kind: DateRangePicker::InputKind::Start,
                        render_children: move |segments: Vec<DateRangePicker::SegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePicker::Segment {
                                    part: seg.kind(),
                                    index: seg.index,
                                }
                            }
                        },
                    }
                    span { "aria-hidden": "true", "–" }
                    DateRangePicker::Input {
                        kind: DateRangePicker::InputKind::End,
                        render_children: move |segments: Vec<DateRangePicker::SegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePicker::Segment {
                                    part: seg.kind(),
                                    index: seg.index,
                                }
                            }
                        },
                    }
                    DateRangePicker::Trigger {
                        aria_label: "Open calendar",
                        CalendarIcon { "aria-hidden": "true", }
                    }
                }
                DateRangePicker::Portal {
                    DateRangePicker::Content {
                        side_offset: 6.0,
                        DateRangePicker::Calendar {
                            render_children: move |snap: DateRangePicker::Snapshot| rsx! {
                                DateRangePicker::Header {
                                    DateRangePicker::PrevButton { ChevronLeft { "aria-hidden": "true" } }
                                    DateRangePicker::Heading {}
                                    DateRangePicker::NextButton { ChevronRight { "aria-hidden": "true" } }
                                }
                                for (month_idx, month) in snap.months.iter().enumerate() {
                                    DateRangePicker::Grid {
                                        month_idx,
                                        DateRangePicker::GridHead {
                                            DateRangePicker::GridRow {
                                                for weekday in &snap.weekdays {
                                                    DateRangePicker::HeadCell { "{weekday}" }
                                                }
                                            }
                                        }
                                        DateRangePicker::GridBody {
                                            for week in &month.weeks {
                                                DateRangePicker::GridRow {
                                                    for date in week {
                                                        DateRangePicker::Cell {
                                                            date: *date,
                                                            month: month.value,
                                                            DateRangePicker::Day {}
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                        }
                    }
                }
            }
        }
    };
    let expected_drp = stringify! {
        DateRangePicker {
            default_value: DateRangePicker::DateValueRange::between(
                DateRangePicker::Date::from_ymd_clamped(2026, 5, 10),
                DateRangePicker::Date::from_ymd_clamped(2026, 5, 16),
            ),
            weekday_format: DateRangePicker::WeekdayFormat::Short,
            fixed_weeks: true,
            DateRangePicker::Label { "Rental days" }
            div {
                DateRangePicker::Input {
                    kind: DateRangePicker::InputKind::Start,
                    render_children: move |segments: Vec<DateRangePicker::SegmentItem>| rsx! {
                        for seg in segments {
                            DateRangePicker::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
                span { "aria-hidden": "true", "–" }
                DateRangePicker::Input {
                    kind: DateRangePicker::InputKind::End,
                    render_children: move |segments: Vec<DateRangePicker::SegmentItem>| rsx! {
                        for seg in segments {
                            DateRangePicker::Segment {
                                part: seg.kind(),
                                index: seg.index,
                            }
                        }
                    },
                }
                DateRangePicker::Trigger {
                    aria_label: "Open calendar",
                    CalendarIcon { "aria-hidden": "true", }
                }
            }
            DateRangePicker::Portal {
                DateRangePicker::Content {
                    side_offset: 6.0,
                    DateRangePicker::Calendar {
                        render_children: move |snap: DateRangePicker::Snapshot| rsx! {
                            DateRangePicker::Header {
                                DateRangePicker::PrevButton { ChevronLeft { "aria-hidden": "true" } }
                                DateRangePicker::Heading {}
                                DateRangePicker::NextButton { ChevronRight { "aria-hidden": "true" } }
                            }
                            for (month_idx, month) in snap.months.iter().enumerate() {
                                DateRangePicker::Grid {
                                    month_idx,
                                    DateRangePicker::GridHead {
                                        DateRangePicker::GridRow {
                                            for weekday in &snap.weekdays {
                                                DateRangePicker::HeadCell { "{weekday}" }
                                            }
                                        }
                                    }
                                    DateRangePicker::GridBody {
                                        for week in &month.weeks {
                                            DateRangePicker::GridRow {
                                                for date in week {
                                                    DateRangePicker::Cell {
                                                        date: *date,
                                                        month: month.value,
                                                        DateRangePicker::Day {}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                    }
                }
            }
        }
    };
    let gen_drp = render_code_with_controls("date-range-picker", &[], false);
    assert!(gen_drp.contains("use monoxus::DateRangePicker;"));
    assert!(!gen_drp.contains("monoxus::foundation::"));
    assert_eq!(preamble_of(&gen_drp), "");
    assert_eq!(body_of(&gen_drp), squash(expected_drp));
}
