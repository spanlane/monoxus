use iconoxus::lucide::{Calendar as CalendarIcon, ChevronLeft, ChevronRight};
use monoxus::DateRangePicker;

rsx! {
    DateRangePicker {
        default_value: DateRangePicker::DateValueRange::between(
            DateRangePicker::Date::from_ymd_clamped(2026, 5, 10),
            DateRangePicker::Date::from_ymd_clamped(2026, 5, 16),
        ),
        weekday_format: DateRangePicker::WeekdayFormat::Short,
        fixed_weeks: true,
        DateRangePicker::Label {
            "Rental days"
        }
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
            span {
                "aria-hidden": "true",
                "–"
            }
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
                CalendarIcon {
                    "aria-hidden": "true",
                }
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