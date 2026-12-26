use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::shared::ScopeHandle;
use monoxus_dom_datetime::{
    calendar::CalendarSnapshot,
    date_field::DateFieldSegmentItem,
    date_picker::{
        DATE_PICKER_OPEN_FOCUS_SELECTOR, DATE_PICKER_PARTS, DatePicker, DatePickerArrow,
        DatePickerCalendar, DatePickerCell, DatePickerClose, DatePickerContent,
        DatePickerContentStatic, DatePickerDay, DatePickerGrid, DatePickerGridBody,
        DatePickerGridHead, DatePickerGridRow, DatePickerHeadCell, DatePickerHeader,
        DatePickerHeading, DatePickerInput, DatePickerLabel, DatePickerMonthSelect,
        DatePickerNextButton, DatePickerPart, DatePickerPortal, DatePickerPrevButton,
        DatePickerRelationships, DatePickerRoot, DatePickerSegment, DatePickerTrigger,
        DatePickerYearSelect, use_date_picker_context,
    },
};
use monoxus_dom_overlays_core::popover::PopoverContext;

use crate::common::vdom::clear_active_overlay_stack;
use super::fixtures::d;

#[test]
fn date_picker_public_contracts_all_24_parts_and_vdom_smoke() {
    clear_active_overlay_stack();
    assert_eq!(DATE_PICKER_PARTS.len(), 11);
    assert_eq!(DatePickerPart::Trigger.as_str(), "trigger");
    assert_eq!(
        DATE_PICKER_OPEN_FOCUS_SELECTOR,
        "[data-calendar-day][data-focused]"
    );

    let scope = ScopeHandle::root("date-picker").child("contract");
    let rels = DatePickerRelationships::new(scope.clone());
    assert_eq!(rels.root_id(), scope.token());
    assert_eq!(rels.open_focus_selector(), DATE_PICKER_OPEN_FOCUS_SELECTOR);

    #[component]
    fn DatePickerVdomApp() -> Element {
        rsx! {
            DatePicker {
                id: "vdom-dp",
                default_value: d(2026, 4, 15),
                default_open: true,
                DatePickerLabel { "Event Date" }
                DatePickerInput {
                    name: Some("event_date".to_string()),
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DatePickerSegment {
                                key: "{seg.index}",
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
                DatePickerTrigger { "Open" }
                DatePickerPortal {
                    DatePickerContent {
                        DatePickerArrow {}
                        DatePickerClose { "Close" }
                        DatePickerCalendar {
                            render_children: move |snap: CalendarSnapshot| rsx! {
                                DatePickerHeader {
                                    DatePickerPrevButton { "<" }
                                    DatePickerHeading {}
                                    DatePickerMonthSelect {}
                                    DatePickerYearSelect {}
                                    DatePickerNextButton { ">" }
                                }
                                for month in snap.months {
                                    DatePickerGrid {
                                        key: "{month.value}",
                                        DatePickerGridHead {
                                            DatePickerGridRow {
                                                for (w_idx, weekday) in snap.weekdays.iter().enumerate() {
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
                                                            DatePickerDay {}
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
                }
            }
            DatePickerRoot {
                id: "vdom-dp-static",
                default_open: true,
                DatePickerTrigger { "Static" }
                DatePickerContentStatic { "Static calendar host" }
            }
        }
    }

    let mut dom = VirtualDom::new(DatePickerVdomApp);
    dom.rebuild_in_place();
    drop(dom);
    clear_active_overlay_stack();
}

#[derive(Clone, Default, PartialEq)]
struct PickerIdProbe {
    root_id: String,
    popover_content_id: String,
    popover_trigger_id: String,
}

#[component]
fn CapturePickerIds(out: Rc<RefCell<PickerIdProbe>>) -> Element {
    let picker = use_date_picker_context();
    let popover = use_context::<PopoverContext>();
    *out.borrow_mut() = PickerIdProbe {
        root_id: picker.rels.root_id().to_string(),
        popover_content_id: popover.relationships.content_id().to_string(),
        popover_trigger_id: popover.relationships.trigger_id().to_string(),
    };
    rsx! {}
}

#[component]
fn MultiPickerIdsHarness(
    first: Rc<RefCell<PickerIdProbe>>,
    second: Rc<RefCell<PickerIdProbe>>,
) -> Element {
    rsx! {
        DatePickerRoot {
            DatePickerTrigger { "First" }
            CapturePickerIds { out: first }
        }
        DatePickerRoot {
            DatePickerTrigger { "Second" }
            CapturePickerIds { out: second }
        }
    }
}

#[test]
fn multi_date_picker_generates_unique_stable_ids() {
    clear_active_overlay_stack();
    let first = Rc::new(RefCell::new(PickerIdProbe::default()));
    let second = Rc::new(RefCell::new(PickerIdProbe::default()));

    let mut dom = VirtualDom::new_with_props(
        MultiPickerIdsHarness,
        MultiPickerIdsHarnessProps {
            first: first.clone(),
            second: second.clone(),
        },
    );
    dom.rebuild_in_place();

    let a = first.borrow().clone();
    let b = second.borrow().clone();
    assert_ne!(a.root_id, b.root_id);
    assert_ne!(a.popover_content_id, b.popover_content_id);
    assert_ne!(a.popover_trigger_id, b.popover_trigger_id);

    drop(dom);
    clear_active_overlay_stack();
}


#[derive(Clone, Props)]
struct DatePickerPositionMethodProbeProps {
    position_method: Option<monoxus::foundation::overlay::FloatingPositionMethod>,
    captured_dp_style: std::rc::Rc<std::cell::RefCell<String>>,
    captured_drp_style: std::rc::Rc<std::cell::RefCell<String>>,
}

impl PartialEq for DatePickerPositionMethodProbeProps {
    fn eq(&self, other: &Self) -> bool {
        self.position_method == other.position_method
            && std::rc::Rc::ptr_eq(&self.captured_dp_style, &other.captured_dp_style)
            && std::rc::Rc::ptr_eq(&self.captured_drp_style, &other.captured_drp_style)
    }
}

#[component]
fn DatePickerPositionMethodProbe(props: DatePickerPositionMethodProbeProps) -> Element {
    let dp_cap = props.captured_dp_style.clone();
    let drp_cap = props.captured_drp_style.clone();
    rsx! {
        monoxus::DatePicker {
            default_open: true,
            monoxus::DatePicker::Trigger { "Pick date" }
            monoxus::DatePicker::Content {
                position_method: props.position_method,
                child: Callback::new(move |fp: monoxus::foundation::compose::FloatingContentChildProps| {
                    let style = fp
                        .wrapper_props
                        .iter()
                        .find(|a| a.name == "style")
                        .and_then(|a| match &a.value {
                            dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    *dp_cap.borrow_mut() = style;
                    rsx! { div { ..fp.wrapper_props, div { ..fp.props, "DP" } } }
                }),
                "DP"
            }
        }
        monoxus::DateRangePicker {
            default_open: true,
            monoxus::DateRangePicker::Trigger { "Pick range" }
            monoxus::DateRangePicker::Content {
                position_method: props.position_method,
                child: Callback::new(move |fp: monoxus::foundation::compose::FloatingContentChildProps| {
                    let style = fp
                        .wrapper_props
                        .iter()
                        .find(|a| a.name == "style")
                        .and_then(|a| match &a.value {
                            dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    *drp_cap.borrow_mut() = style;
                    rsx! { div { ..fp.wrapper_props, div { ..fp.props, "DRP" } } }
                }),
                "DRP"
            }
        }
    }
}

#[test]
fn test_date_picker_and_date_range_picker_content_position_method_prop() {
    use monoxus::foundation::overlay::FloatingPositionMethod;
    use std::{cell::RefCell, rc::Rc};

    for (label, prop_val) in [
        ("default (None)", None),
        ("Some(Absolute)", Some(FloatingPositionMethod::Absolute)),
        ("Some(Fixed)", Some(FloatingPositionMethod::Fixed)),
    ] {
        let dp_style = Rc::new(RefCell::new(String::new()));
        let drp_style = Rc::new(RefCell::new(String::new()));
        let mut dom = VirtualDom::new_with_props(
            DatePickerPositionMethodProbe,
            DatePickerPositionMethodProbeProps {
                position_method: prop_val,
                captured_dp_style: dp_style.clone(),
                captured_drp_style: drp_style.clone(),
            },
        );
        dom.rebuild_in_place();

        for (kind, style) in [
            ("DatePicker::Content", dp_style.borrow().clone()),
            ("DateRangePicker::Content", drp_style.borrow().clone()),
        ] {
            assert!(
                style.contains("visibility: hidden; pointer-events: none;"),
                "{kind} ({label}): Frame-0 measuring style must hide wrapper, got: {style}"
            );
            #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
            assert!(
                style.starts_with("position: fixed;"),
                "{kind} ({label}): Blitz Native must coerce to position: fixed, got: {style}"
            );
            #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
            {
                let expected_prefix = match prop_val {
                    Some(FloatingPositionMethod::Fixed) => "position: fixed;",
                    None | Some(FloatingPositionMethod::Absolute) => "position: absolute;",
                };
                assert!(
                    style.starts_with(expected_prefix),
                    "{kind} ({label}): expected prefix `{expected_prefix}`, got: {style}"
                );
            }
        }
    }
}
