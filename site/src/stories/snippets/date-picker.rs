use iconoxus::lucide::{Calendar as CalendarIcon, ChevronLeft, ChevronRight};
use monoxus::DatePicker;

rsx! {
    DatePicker {
        default_value: DatePicker::Date::from_ymd_clamped(2026, 5, 14),
        weekday_format: DatePicker::WeekdayFormat::Short,
        fixed_weeks: true,
        div {
            DatePicker::Label {
                "Birthday"
            }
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
                    CalendarIcon {
                        "aria-hidden": "true",
                    }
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