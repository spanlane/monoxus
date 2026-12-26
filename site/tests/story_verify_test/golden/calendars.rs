use dioxus::prelude::*;
use iconoxus::lucide::{ChevronLeft, ChevronRight};
use monoxus::{Button, Calendar, RangeCalendar, Separator};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn calendar_and_range_calendar_stories_codegen_match_rustc_compiled_golden() {
    // 1. calendar (default)
    let _compiled_calendar: fn() -> Element = || {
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
    };
    let expected_calendar = stringify! {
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
    };
    let generated_calendar = render_code_with_controls("calendar", &[], false);
    assert!(generated_calendar.contains("use monoxus::Calendar;"));
    assert!(!generated_calendar.contains("monoxus::foundation::"));
    assert_eq!(preamble_of(&generated_calendar), "");
    assert_eq!(body_of(&generated_calendar), squash(expected_calendar));

    // 2. calendar-selects (custom month/year formats)
    let _compiled_selects: fn() -> Element = || {
        rsx! {
            Calendar {
                default_value: Calendar::Date::from_ymd_clamped(2026, 5, 14),
                weekday_format: Calendar::WeekdayFormat::Short,
                fixed_weeks: true,
                month_format: Calendar::MonthFormat::Short,
                year_format: Calendar::YearFormat::TwoDigit,
                render_children: move |snap: Calendar::Snapshot| rsx! {
                    Calendar::Header {
                        Calendar::MonthSelect {}
                        Calendar::YearSelect {}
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
    };
    let expected_selects = stringify! {
        Calendar {
            default_value: Calendar::Date::from_ymd_clamped(2026, 5, 14),
            weekday_format: Calendar::WeekdayFormat::Short,
            fixed_weeks: true,
            month_format: Calendar::MonthFormat::Short,
            year_format: Calendar::YearFormat::TwoDigit,
            render_children: move |snap: Calendar::Snapshot| rsx! {
                Calendar::Header {
                    Calendar::MonthSelect {}
                    Calendar::YearSelect {}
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
    };
    let gen_selects = render_code_with_controls(
        "calendar-selects",
        &[
            ("month_format", ControlValue::Choice("short".into())),
            ("year_format", ControlValue::Choice("two-digit".into())),
        ],
        false,
    );
    assert_eq!(preamble_of(&gen_selects), "");
    assert_eq!(body_of(&gen_selects), squash(expected_selects));

    // 3. calendar-presets
    let _compiled_presets: fn() -> Element = || {
        let base_date = Calendar::Date::from_ymd_clamped(2026, 5, 14);
        let mut selected = use_signal(|| Some(base_date));
        let presets: [(&str, Calendar::Date); 6] = [
            ("Today", base_date),
            ("Tomorrow", base_date.add_days(1)),
            ("In 3 days", base_date.add_days(3)),
            ("In a week", base_date.add_days(7)),
            ("In a month", base_date.add_months_clamped(1)),
            ("In a year", base_date.add_years_clamped(1)),
        ];
        rsx! {
            div {
                Calendar {
                    value: selected(),
                    weekday_format: Calendar::WeekdayFormat::Short,
                    fixed_weeks: true,
                    on_value_change: move |next| selected.set(next),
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
                Separator {}
                div {
                    for (label, target_date) in presets {
                        Button {
                            on_click: move |_| selected.set(Some(target_date)),
                            "{label}"
                        }
                    }
                }
            }
        }
    };
    let expected_presets_preamble = stringify! {
        let base_date = Calendar::Date::from_ymd_clamped(2026, 5, 14);
        let mut selected = use_signal(|| Some(base_date));
        let presets: [(&str, Calendar::Date); 6] = [
            ("Today", base_date),
            ("Tomorrow", base_date.add_days(1)),
            ("In 3 days", base_date.add_days(3)),
            ("In a week", base_date.add_days(7)),
            ("In a month", base_date.add_months_clamped(1)),
            ("In a year", base_date.add_years_clamped(1)),
        ];
    };
    let expected_presets = stringify! {
        div {
            Calendar {
                value: selected(),
                weekday_format: Calendar::WeekdayFormat::Short,
                fixed_weeks: true,
                on_value_change: move |next| selected.set(next),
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
            Separator {}
            div {
                for (label, target_date) in presets {
                    Button {
                        on_click: move |_| selected.set(Some(target_date)),
                        "{label}"
                    }
                }
            }
        }
    };
    let gen_presets = render_code_with_controls("calendar-presets", &[], false);
    assert_eq!(preamble_of(&gen_presets), squash(expected_presets_preamble));
    assert_eq!(body_of(&gen_presets), squash(expected_presets));

    // 4. calendar-max-days
    let expected_max = stringify! {
        Calendar {
            mode: Calendar::Mode::Multiple,
            default_values: vec![
                Calendar::Date::from_ymd_clamped(2026, 5, 12),
                Calendar::Date::from_ymd_clamped(2026, 5, 14),
            ],
            weekday_format: Calendar::WeekdayFormat::Short,
            max_days: 3,
            fixed_weeks: true,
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
    };
    let gen_max = render_code_with_controls("calendar-max-days", &[], false);
    assert_eq!(preamble_of(&gen_max), "");
    assert_eq!(body_of(&gen_max), squash(expected_max));

    // 5. range-calendar (default + Monday start)
    let _compiled_range: fn() -> Element = || {
        rsx! {
            RangeCalendar {
                default_value: RangeCalendar::DateRange::between(
                    RangeCalendar::Date::from_ymd_clamped(2026, 5, 10),
                    RangeCalendar::Date::from_ymd_clamped(2026, 5, 16),
                ),
                fixed_weeks: true,
                week_starts_on: RangeCalendar::Weekday::Monday,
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
    };
    let expected_range = stringify! {
        RangeCalendar {
            default_value: RangeCalendar::DateRange::between(
                RangeCalendar::Date::from_ymd_clamped(2026, 5, 10),
                RangeCalendar::Date::from_ymd_clamped(2026, 5, 16),
            ),
            fixed_weeks: true,
            week_starts_on: RangeCalendar::Weekday::Monday,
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
    };
    let gen_range = render_code_with_controls(
        "range-calendar",
        &[("week_starts_on", ControlValue::Choice("monday".into()))],
        false,
    );
    assert!(gen_range.contains("use monoxus::RangeCalendar;"));
    assert!(!gen_range.contains("monoxus::foundation::"));
    assert_eq!(preamble_of(&gen_range), "");
    assert_eq!(body_of(&gen_range), squash(expected_range));

    // 6. range-calendar-min-max
    let expected_min_max = stringify! {
        RangeCalendar {
            default_value: RangeCalendar::DateRange::between(
                RangeCalendar::Date::from_ymd_clamped(2026, 5, 10),
                RangeCalendar::Date::from_ymd_clamped(2026, 5, 16),
            ),
            min_value: RangeCalendar::Date::from_ymd_clamped(2026, 5, 4),
            max_value: RangeCalendar::Date::from_ymd_clamped(2026, 5, 25),
            weekday_format: RangeCalendar::WeekdayFormat::Short,
            min_days: 3,
            max_days: 10,
            fixed_weeks: true,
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
    };
    let gen_min_max = render_code_with_controls("range-calendar-min-max", &[], false);
    assert_eq!(preamble_of(&gen_min_max), "");
    assert_eq!(body_of(&gen_min_max), squash(expected_min_max));

    // 7. range-calendar-exclude-disabled
    let expected_excl = stringify! {
        RangeCalendar {
            default_value: RangeCalendar::DateRange::between(
                RangeCalendar::Date::from_ymd_clamped(2026, 5, 11),
                RangeCalendar::Date::from_ymd_clamped(2026, 5, 15),
            ),
            weekday_format: RangeCalendar::WeekdayFormat::Short,
            exclude_disabled: true,
            fixed_weeks: true,
            is_date_disabled: move |d: RangeCalendar::Date| matches!(d.weekday(), RangeCalendar::Weekday::Saturday | RangeCalendar::Weekday::Sunday),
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
    };
    let gen_excl = render_code_with_controls("range-calendar-exclude-disabled", &[], false);
    assert_eq!(preamble_of(&gen_excl), "");
    assert_eq!(body_of(&gen_excl), squash(expected_excl));
}
