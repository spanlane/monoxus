use monoxus::foundation::date_time::{CalendarDate, DateValue};
#[cfg(feature = "native")]
use dioxus::prelude::*;
#[cfg(feature = "native")]
use monoxus::foundation::date_time::CalendarMonth;
#[cfg(feature = "native")]
use monoxus_dom_datetime::date_range_picker::{
    DateRangePickerCell, DateRangePickerDay, DateRangePickerGrid, DateRangePickerGridBody,
    DateRangePickerGridHead, DateRangePickerGridRow, DateRangePickerHeadCell,
};

pub(super) fn d(y: i32, m: u8, day: u8) -> DateValue {
    DateValue::Date(CalendarDate::new(y, m, day).expect("valid date"))
}

#[cfg(feature = "native")]
#[component]
pub(super) fn DateRangePickerMonthGrid(month: CalendarMonth, weekdays: Vec<String>) -> Element {
    rsx! {
        DateRangePickerGrid {
            DateRangePickerGridHead {
                DateRangePickerGridRow {
                    for (w_idx, weekday) in weekdays.iter().enumerate() {
                        DateRangePickerHeadCell { key: "{w_idx}", "{weekday}" }
                    }
                }
            }
            DateRangePickerGridBody {
                for (w_idx, week) in month.weeks.iter().enumerate() {
                    DateRangePickerGridRow {
                        key: "{w_idx}",
                        for date in week.iter().copied() {
                            DateRangePickerCell {
                                key: "{date}",
                                date,
                                month: month.value,
                                DateRangePickerDay {
                                    style: "display: inline-block; width: 28px; height: 28px;",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
