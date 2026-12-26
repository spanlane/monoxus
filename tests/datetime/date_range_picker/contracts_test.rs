use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::{
    date_time::DateValueRange,
    shared::ScopeHandle,
};
use monoxus_dom_datetime::{
    date_field::DateFieldSegmentItem,
    date_range_field::RangeFieldInputKind,
    date_range_picker::{
        DATE_RANGE_PICKER_OPEN_FOCUS_SELECTOR, DATE_RANGE_PICKER_PARTS, DateRangePicker,
        DateRangePickerArrow, DateRangePickerCalendar, DateRangePickerCell, DateRangePickerClose,
        DateRangePickerContent, DateRangePickerContentStatic, DateRangePickerDay,
        DateRangePickerGrid, DateRangePickerGridBody, DateRangePickerGridHead,
        DateRangePickerGridRow, DateRangePickerHeadCell, DateRangePickerHeader,
        DateRangePickerHeading, DateRangePickerInput, DateRangePickerLabel,
        DateRangePickerMonthSelect, DateRangePickerNextButton, DateRangePickerPart,
        DateRangePickerPortal, DateRangePickerPrevButton, DateRangePickerRelationships,
        DateRangePickerRoot, DateRangePickerSegment, DateRangePickerTrigger,
        DateRangePickerYearSelect, use_date_range_picker_context,
    },
    range_calendar::RangeCalendarSnapshot,
};
use monoxus_dom_overlays_core::popover::PopoverContext;

use crate::common::vdom::clear_active_overlay_stack;
use super::fixtures::d;

#[test]
fn date_range_picker_public_contracts_all_24_parts_and_vdom_smoke() {
    clear_active_overlay_stack();
    assert_eq!(DATE_RANGE_PICKER_PARTS.len(), 11);
    assert_eq!(DateRangePickerPart::Portal.as_str(), "portal");
    assert_eq!(
        DateRangePickerPart::ContentStatic.as_str(),
        "content-static"
    );
    assert_eq!(
        DATE_RANGE_PICKER_OPEN_FOCUS_SELECTOR,
        "[data-range-calendar-day][data-focused]"
    );

    let scope = ScopeHandle::root("date-range-picker").child("contract");
    let rels = DateRangePickerRelationships::new(scope.clone());
    assert_eq!(rels.root_id(), scope.token());
    assert_eq!(
        rels.open_focus_selector(),
        DATE_RANGE_PICKER_OPEN_FOCUS_SELECTOR
    );

    #[component]
    fn DateRangePickerVdomApp() -> Element {
        rsx! {
            DateRangePicker {
                id: "vdom-drp",
                default_value: DateValueRange::new(Some(d(2026, 4, 10)), Some(d(2026, 4, 15))),
                default_open: true,
                DateRangePickerLabel { "Stay" }
                DateRangePickerInput {
                    kind: RangeFieldInputKind::Start,
                    name: Some("check_in".to_string()),
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DateRangePickerSegment {
                                key: "{seg.index}",
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
                DateRangePickerInput {
                    kind: RangeFieldInputKind::End,
                    name: Some("check_out".to_string()),
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DateRangePickerSegment {
                                key: "{seg.index}",
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
                DateRangePickerTrigger { "Open" }
                DateRangePickerPortal {
                    DateRangePickerContent {
                        DateRangePickerArrow {}
                        DateRangePickerClose { "Close" }
                        DateRangePickerCalendar {
                            render_children: move |snap: RangeCalendarSnapshot| rsx! {
                                DateRangePickerHeader {
                                    DateRangePickerPrevButton { "<" }
                                    DateRangePickerHeading {}
                                    DateRangePickerMonthSelect {}
                                    DateRangePickerYearSelect {}
                                    DateRangePickerNextButton { ">" }
                                }
                                for month in snap.months {
                                    DateRangePickerGrid {
                                        key: "{month.value}",
                                        DateRangePickerGridHead {
                                            DateRangePickerGridRow {
                                                for (w_idx, weekday) in snap.weekdays.iter().enumerate() {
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
                                                            DateRangePickerDay {}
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
            DateRangePickerRoot {
                id: "vdom-drp-static",
                default_open: true,
                DateRangePickerTrigger { "Static" }
                DateRangePickerContentStatic { "Static range calendar host" }
            }
        }
    }

    let mut dom = VirtualDom::new(DateRangePickerVdomApp);
    dom.rebuild_in_place();
    drop(dom);
    clear_active_overlay_stack();
}

#[derive(Clone, Default, PartialEq)]
struct RangePickerIdProbe {
    root_id: String,
    popover_content_id: String,
}

#[component]
fn CaptureRangePickerIds(out: Rc<RefCell<RangePickerIdProbe>>) -> Element {
    let picker = use_date_range_picker_context();
    let popover = use_context::<PopoverContext>();
    *out.borrow_mut() = RangePickerIdProbe {
        root_id: picker.rels.root_id().to_string(),
        popover_content_id: popover.relationships.content_id().to_string(),
    };
    rsx! {}
}

#[component]
fn MultiRangePickerIdsHarness(
    first: Rc<RefCell<RangePickerIdProbe>>,
    second: Rc<RefCell<RangePickerIdProbe>>,
) -> Element {
    rsx! {
        DateRangePickerRoot {
            DateRangePickerTrigger { "First" }
            CaptureRangePickerIds { out: first }
        }
        DateRangePickerRoot {
            DateRangePickerTrigger { "Second" }
            CaptureRangePickerIds { out: second }
        }
    }
}

#[test]
fn multi_date_range_picker_generates_unique_stable_ids() {
    clear_active_overlay_stack();
    let first = Rc::new(RefCell::new(RangePickerIdProbe::default()));
    let second = Rc::new(RefCell::new(RangePickerIdProbe::default()));

    let mut dom = VirtualDom::new_with_props(
        MultiRangePickerIdsHarness,
        MultiRangePickerIdsHarnessProps {
            first: first.clone(),
            second: second.clone(),
        },
    );
    dom.rebuild_in_place();

    assert_ne!(first.borrow().root_id, second.borrow().root_id);
    assert_ne!(
        first.borrow().popover_content_id,
        second.borrow().popover_content_id
    );

    drop(dom);
    clear_active_overlay_stack();
}
