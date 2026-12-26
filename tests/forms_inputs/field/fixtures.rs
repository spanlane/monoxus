#![allow(dead_code)]

use dioxus::prelude::*;
#[cfg(feature = "native")]
use monoxus_dom_forms::checkbox::{CheckboxRoot, CheckedState};
#[cfg(feature = "native")]
use monoxus_dom_forms::field::use_field_control;

#[component]
pub(super) fn BoundInput(
    #[props(default)] id_override: Option<String>,
    #[props(default = "text")] r#type: &'static str,
) -> Element {
    let handle = monoxus_dom_forms::field::use_field_control_with_id(id_override);
    let attrs = handle
        .as_ref()
        .map(|h| h.to_global_attributes())
        .unwrap_or_default();
    rsx! {
        input {
            r#type: r#type,
            ..attrs,
        }
    }
}

#[cfg(feature = "native")]
#[component]
pub(super) fn FieldBoundCheckbox(
    probe_attr: &'static str,
    checked: Signal<CheckedState>,
    on_toggle: EventHandler<CheckedState>,
) -> Element {
    let handle = use_field_control().expect("inside FieldControl");
    let id = handle.id().to_owned();
    let mut attrs = handle.to_global_attributes();
    // Remove duplicate id since CheckboxRoot takes explicit id prop
    attrs.retain(|a| a.name != "id");
    rsx! {
        CheckboxRoot {
            id: id,
            checked: Some(checked()),
            on_checked_change: move |next| on_toggle.call(next),
            "data-probe": probe_attr,
            attributes: attrs,
            span { "box" }
        }
    }
}

#[cfg(feature = "native")]
pub(super) fn m3a_date(y: i32, m: u8, d: u8) -> monoxus::foundation::date_time::DateValue {
    monoxus::foundation::date_time::DateValue::Date(
        monoxus::foundation::date_time::CalendarDate::new(y, m, d).unwrap(),
    )
}

pub(super) fn m3a_time(h: u8, m: u8) -> monoxus::foundation::date_time::TimeValue {
    monoxus::foundation::date_time::TimeValue::Time(
        monoxus::foundation::date_time::CalendarTime::from_hms(h, m, 0).unwrap(),
    )
}
