use monoxus::foundation::date_time::{CalendarDate, DateValue};
#[cfg(feature = "native")]
use dioxus::prelude::*;
#[cfg(feature = "native")]
use monoxus::foundation::date_time::CalendarMonth;
#[cfg(feature = "native")]
use monoxus_dom_datetime::date_picker::{
    DatePickerCell, DatePickerDay, DatePickerGrid, DatePickerGridBody, DatePickerGridHead,
    DatePickerGridRow, DatePickerHeadCell,
};

pub(super) fn d(y: i32, m: u8, day: u8) -> DateValue {
    DateValue::Date(CalendarDate::new(y, m, day).expect("valid date"))
}

#[cfg(feature = "native")]
#[component]
pub(super) fn DatePickerMonthGrid(month: CalendarMonth, weekdays: Vec<String>) -> Element {
    rsx! {
        DatePickerGrid {
            DatePickerGridHead {
                DatePickerGridRow {
                    for (w_idx, weekday) in weekdays.iter().enumerate() {
                        DatePickerHeadCell { key: "{w_idx}", "{weekday}" }
                    }
                }
            }
            DatePickerGridBody {
                for (w_idx, week) in month.weeks.iter().enumerate() {
                    DatePickerGridRow {
                        key: "{w_idx}",
                        for date in week.iter().copied() {
                            DatePickerCell {
                                key: "{date}",
                                date,
                                month: month.value,
                                DatePickerDay {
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
