use iconoxus::lucide::{ChevronLeft, ChevronRight};
use monoxus::RangeCalendar;

rsx! {
    RangeCalendar {
        default_value: RangeCalendar::DateRange::between(
            RangeCalendar::Date::from_ymd_clamped(2026, 5, 10),
            RangeCalendar::Date::from_ymd_clamped(2026, 5, 16),
        ),
        fixed_weeks: true,
        weekday_format: RangeCalendar::WeekdayFormat::Short,
        render_children: move |snap: RangeCalendar::Snapshot| rsx! {
            RangeCalendar::Header {
                RangeCalendar::PrevButton { ChevronLeft { "aria-hidden": "true" } }
                RangeCalendar::Heading {}
                RangeCalendar::NextButton { ChevronRight { "aria-hidden": "true" } }
            }
            for (month_idx, month) in snap.months.iter().enumerate() {
                RangeCalendar::Grid {
                    month_idx,
                    RangeCalendar::GridHead {
                        RangeCalendar::GridRow {
                            for weekday in &snap.weekdays {
                                RangeCalendar::HeadCell { "{weekday}" }
                            }
                        }
                    }
                    RangeCalendar::GridBody {
                        for week in &month.weeks {
                            RangeCalendar::GridRow {
                                for date in week {
                                    RangeCalendar::Cell {
                                        date: *date,
                                        month: month.value,
                                        RangeCalendar::Day {}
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