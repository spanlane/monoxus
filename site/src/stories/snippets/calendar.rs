use iconoxus::lucide::{ChevronLeft, ChevronRight};
use monoxus::Calendar;

rsx! {
    Calendar {
        default_value: Calendar::Date::from_ymd_clamped(2026, 5, 14),
        fixed_weeks: true,
        weekday_format: Calendar::WeekdayFormat::Short,
        render_children: move |snap: Calendar::Snapshot| rsx! {
            Calendar::Header {
                Calendar::PrevButton { ChevronLeft { "aria-hidden": "true" } }
                Calendar::Heading {}
                Calendar::NextButton { ChevronRight { "aria-hidden": "true" } }
            }
            for (month_idx, month) in snap.months.iter().enumerate() {
                Calendar::Grid {
                    month_idx,
                    Calendar::GridHead {
                        Calendar::GridRow {
                            for weekday in &snap.weekdays {
                                Calendar::HeadCell { "{weekday}" }
                            }
                        }
                    }
                    Calendar::GridBody {
                        for week in &month.weeks {
                            Calendar::GridRow {
                                for date in week {
                                    Calendar::Cell {
                                        date: *date,
                                        month: month.value,
                                        Calendar::Day {}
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