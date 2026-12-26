use monoxus::foundation::date_time::CalendarDate;
#[cfg(feature = "native")]
use dioxus::prelude::*;
#[cfg(feature = "native")]
use monoxus::foundation::date_time::{MonthFormat, YearFormat};
#[cfg(feature = "native")]
use monoxus_dom_datetime::calendar::use_calendar_context;
#[cfg(feature = "native")]
use monoxus_dom_select::select::{
    SelectList, SelectPopup, SelectPositioner, SelectItem, SelectItemData, SelectItemIndicator, SelectItemText, SelectPortal,
    SelectRoot, SelectTrigger, SelectValue,
};

pub(super) fn d(y: i32, m: u8, day: u8) -> CalendarDate {
    CalendarDate::new(y, m, day).expect("valid test date")
}

#[cfg(feature = "native")]
#[component]
pub(super) fn NativeCalendarCustomSelect(attrs: Vec<Attribute>, trigger_tag: &'static str) -> Element {
    let ctx = use_calendar_context();
    let is_month = trigger_tag.contains("month");
    let is_disabled = attrs.iter().any(|a| a.name == "disabled");
    let current_val = if is_month {
        ctx.current_month().to_string()
    } else {
        ctx.current_year().to_string()
    };
    let items = if is_month {
        ctx.month_options(MonthFormat::Long)
    } else {
        ctx.year_options(YearFormat::Numeric)
    };
    let select_items: Vec<SelectItemData> = items
        .iter()
        .map(|o| SelectItemData::new(o.value_string(), o.label.clone(), false))
        .collect();
    let selected_label = items
        .iter()
        .find(|o| o.value_string() == current_val)
        .map(|o| o.label.clone())
        .unwrap_or_default();

    let mut ctx_change = ctx.clone();
    let mut ctx_probe_sel = ctx.clone();
    let mut ctx_probe_val = ctx.clone();

    rsx! {
        div {
            "data-select-slot": "{trigger_tag}",
            "data-slot-label": "{selected_label}",
            SelectRoot {
                id: trigger_tag.to_string(),
                items: Some(select_items),
                value: Some(current_val.clone()),
                disabled: is_disabled,
                on_value_change: move |next: Option<String>| {
                    if is_disabled {
                        return;
                    }
                    if let Some(s) = next
                        && let Ok(v) = s.parse::<i32>()
                    {
                        if is_month {
                            if let Ok(m) = u8::try_from(v) {
                                ctx_change.set_month(m);
                            }
                        } else {
                            ctx_change.set_year(v);
                        }
                    }
                },
                SelectTrigger {
                    style: "min-width: 110px; height: 30px;",
                    SelectValue {}
                }
                SelectPortal {
                    SelectPositioner {
                        align_item_with_trigger: false,
                        SelectPopup {
                        style: "background: white;",
                        SelectList {
                            style: "max-height: 200px;",
                            for opt in items {
                                {
                                    let opt_val = opt.value_string();
                                    let is_selected = opt_val == current_val;
                                    rsx! {
                                        SelectItem {
                                            key: "{opt.value}",
                                            value: opt_val,
                                            text: opt.label.clone(),
                                            SelectItemText { "{opt.label}" }
                                            SelectItemIndicator {
                                                if is_selected { "✓" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                }
            }
            button {
                id: "{trigger_tag}-probe-on-select",
                r#type: "button",
                onclick: move |_| {
                    if is_disabled {
                        return;
                    }
                    if is_month {
                        ctx_probe_sel.set_month(9);
                    } else {
                        ctx_probe_sel.set_year(2027);
                    }
                },
                "on_select"
            }
            button {
                id: "{trigger_tag}-probe-on-value-change",
                r#type: "button",
                onclick: move |_| {
                    if is_disabled {
                        return;
                    }
                    if is_month {
                        ctx_probe_val.set_month(10);
                    } else {
                        ctx_probe_val.set_year(2028);
                    }
                },
                "on_value_change"
            }
        }
    }
}
