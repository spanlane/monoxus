#[allow(dead_code)]
mod common;

mod checkbox;
mod radio_group;
mod toggle_group;

mod button_test;
mod field_test;
mod label_test;
mod meter_test;
mod pin_input_test;
mod progress_test;
mod rating_group_test;
mod slider_test;
mod switch_test;
mod toggle_test;
mod toolbar_test;

#[cfg(feature = "native")]
mod native_pin_input_test;
