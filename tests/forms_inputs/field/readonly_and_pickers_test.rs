#[allow(unused_imports)]
use dioxus::prelude::*;
#[allow(unused_imports)]
use monoxus_dom_forms::checkbox::{CheckboxRoot, CheckedState};
#[allow(unused_imports)]
use monoxus_dom_forms::field::{
    Field, FieldControl, FieldControlAttrs, FieldDescription, FieldError, FieldErrorLiveMode,
    FieldLabel, FieldLegend, FieldLegendVariant, FieldOrientation, FieldRoot, FieldSet,
    use_field_control,
};

#[allow(unused_imports)]
use crate::common::native_fixture::*;
#[allow(unused_imports)]
use super::fixtures::{BoundInput, FieldBoundCheckbox, m3a_date, m3a_time};

/// two-way `Option<Signal<T>>` compatibility.
#[component]
fn M3aFmCtl02Scenario() -> Element {
    use monoxus_dom_select::combobox::{
        ComboboxPopup, ComboboxInput, ComboboxItem, ComboboxItemData, ComboboxRoot,
        ComboboxTrigger,
    };
    use monoxus_dom_datetime::date_field::{
        DateFieldInput, DateFieldRoot, DateFieldSegment, DateFieldSegmentItem,
    };
    use monoxus_dom_datetime::date_picker::{
        DatePickerInput, DatePickerRoot, DatePickerSegment, DatePickerTrigger,
    };
    use monoxus_dom_datetime::date_range_field::{
        DateRangeFieldInput, DateRangeFieldRoot, DateRangeFieldSegment, RangeFieldInputKind,
    };
    use monoxus_dom_datetime::date_range_picker::{
        DateRangePickerInput, DateRangePickerRoot, DateRangePickerSegment,
    };
    use monoxus::foundation::date_time::{
        CalendarLocale, DateValue, DateValueRange, TimeGranularity, TimeRange, TimeValue,
    };
    use monoxus_dom_datetime::time_field::{
        TimeFieldInput, TimeFieldRoot, TimeFieldSegment, TimeFieldSegmentItem,
    };
    use monoxus_dom_datetime::time_range_field::{
        TimeRangeFieldInput, TimeRangeFieldRoot, TimeRangeFieldSegment,
    };

    // 1. Combobox: ReadOnly controlled value + controlled two-way callback
    let cbx_ro_src = use_signal(|| Some("a".to_string()));
    let cbx_ro: ReadSignal<Option<String>> = cbx_ro_src.into();
    let mut cbx_ro_proposed = use_signal(Vec::<String>::new);
    let mut cbx_tw = use_signal(|| Some("a".to_string()));

    // 2. DateField: ReadOnly controlled value (complete + partial) + controlled two-way callback
    let df_ro_src = use_signal(|| Some(m3a_date(2025, 5, 10)));
    let df_ro: ReadSignal<Option<DateValue>> = df_ro_src.into();
    let mut df_ro_proposed = use_signal(Vec::<String>::new);
    let df_partial_src = use_signal(|| None::<DateValue>);
    let df_partial_ro: ReadSignal<Option<DateValue>> = df_partial_src.into();
    let mut df_partial_proposed = use_signal(Vec::<String>::new);
    let mut df_tw = use_signal(|| Some(m3a_date(2025, 5, 10)));

    // 3. TimeField: ReadOnly controlled value + controlled two-way callback
    let tf_ro_src = use_signal(|| Some(m3a_time(9, 30)));
    let tf_ro: ReadSignal<Option<TimeValue>> = tf_ro_src.into();
    let mut tf_ro_proposed = use_signal(Vec::<String>::new);
    let mut tf_tw = use_signal(|| Some(m3a_time(9, 30)));

    // 4. DateRangeField: ReadOnly controlled value + controlled two-way callback
    let drf_ro_src = use_signal(|| DateValueRange {
        start: Some(m3a_date(2025, 5, 10)),
        end: Some(m3a_date(2025, 5, 20)),
    });
    let drf_ro: ReadSignal<DateValueRange> = drf_ro_src.into();
    let mut drf_ro_proposed = use_signal(Vec::<String>::new);
    let mut drf_tw = use_signal(|| DateValueRange {
        start: Some(m3a_date(2025, 5, 10)),
        end: Some(m3a_date(2025, 5, 20)),
    });

    // 5. TimeRangeField: ReadOnly controlled value + controlled two-way callback
    let trf_ro_src = use_signal(|| TimeRange {
        start: Some(m3a_time(9, 0)),
        end: Some(m3a_time(17, 0)),
    });
    let trf_ro: ReadSignal<TimeRange> = trf_ro_src.into();
    let mut trf_ro_proposed = use_signal(Vec::<String>::new);
    let mut trf_tw = use_signal(|| TimeRange {
        start: Some(m3a_time(9, 0)),
        end: Some(m3a_time(17, 0)),
    });

    // 6. DatePicker: ReadOnly controlled value + controlled two-way callback
    let dp_ro_src = use_signal(|| Some(m3a_date(2025, 5, 10)));
    let dp_ro: ReadSignal<Option<DateValue>> = dp_ro_src.into();
    let mut dp_ro_proposed = use_signal(Vec::<String>::new);
    let mut dp_tw = use_signal(|| Some(m3a_date(2025, 5, 10)));

    // 7. DateRangePicker: ReadOnly controlled value + controlled two-way callback
    let drp_ro_src = use_signal(|| DateValueRange {
        start: Some(m3a_date(2025, 5, 10)),
        end: Some(m3a_date(2025, 5, 20)),
    });
    let drp_ro: ReadSignal<DateValueRange> = drp_ro_src.into();
    let mut drp_ro_proposed = use_signal(Vec::<String>::new);
    let mut drp_tw = use_signal(|| DateValueRange {
        start: Some(m3a_date(2025, 5, 10)),
        end: Some(m3a_date(2025, 5, 20)),
    });

    let fmt_opt_date = |v: Option<DateValue>| {
        v.map(|d| d.to_iso_string())
            .unwrap_or_else(|| "none".to_string())
    };
    let fmt_opt_time = |v: Option<TimeValue>| {
        v.map(|t| t.time().to_iso_string())
            .unwrap_or_else(|| "none".to_string())
    };

    rsx! {
        div { style: "padding: 16px; display: flex; flex-direction: column; gap: 10px;",
            div {
                id: "m3a-ctl02-probe",
                "data-cbx-ro-sig": "{cbx_ro_src().unwrap_or_default()}",
                "data-cbx-ro-prop": "{cbx_ro_proposed.read().join(\",\")}",
                "data-cbx-tw-sig": "{cbx_tw().unwrap_or_default()}",
                "data-df-ro-sig": "{fmt_opt_date(df_ro_src())}",
                "data-df-ro-prop": "{df_ro_proposed.read().join(\",\")}",
                "data-df-partial-sig": "{fmt_opt_date(df_partial_src())}",
                "data-df-partial-prop": "{df_partial_proposed.read().join(\",\")}",
                "data-df-tw-sig": "{fmt_opt_date(df_tw())}",
                "data-tf-ro-sig": "{fmt_opt_time(tf_ro_src())}",
                "data-tf-ro-prop": "{tf_ro_proposed.read().join(\",\")}",
                "data-tf-tw-sig": "{fmt_opt_time(tf_tw())}",
                "data-drf-ro-sig": "{fmt_opt_date(drf_ro_src().start)}..{fmt_opt_date(drf_ro_src().end)}",
                "data-drf-ro-prop": "{drf_ro_proposed.read().join(\",\")}",
                "data-drf-tw-sig": "{fmt_opt_date(drf_tw().start)}..{fmt_opt_date(drf_tw().end)}",
                "data-trf-ro-sig": "{fmt_opt_time(trf_ro_src().start)}..{fmt_opt_time(trf_ro_src().end)}",
                "data-trf-ro-prop": "{trf_ro_proposed.read().join(\",\")}",
                "data-trf-tw-sig": "{fmt_opt_time(trf_tw().start)}..{fmt_opt_time(trf_tw().end)}",
                "data-dp-ro-sig": "{fmt_opt_date(dp_ro_src())}",
                "data-dp-ro-prop": "{dp_ro_proposed.read().join(\",\")}",
                "data-dp-tw-sig": "{fmt_opt_date(dp_tw())}",
                "data-drp-ro-sig": "{fmt_opt_date(drp_ro_src().start)}..{fmt_opt_date(drp_ro_src().end)}",
                "data-drp-ro-prop": "{drp_ro_proposed.read().join(\",\")}",
                "data-drp-tw-sig": "{fmt_opt_date(drp_tw().start)}..{fmt_opt_date(drp_tw().end)}",
            }

            // 1a. Combobox ReadOnly rejecting
            ComboboxRoot {
                id: "m3a-cbx-ro",
                name: Some("cbx_ro".to_string()),
                value: Some(cbx_ro()),
                items: vec![
                    ComboboxItemData::new("a", "Alpha", false),
                    ComboboxItemData::new("b", "Beta", false),
                ],
                on_value_change: move |v: Option<String>| {
                    cbx_ro_proposed.write().push(v.unwrap_or_else(|| "none".to_string()));
                },
                ComboboxInput { id: "m3a-cbx-ro-in", style: "width: 120px; height: 24px;" }
                ComboboxTrigger { id: "m3a-cbx-ro-trig", style: "width: 28px; height: 24px;", "v" }
                ComboboxPopup {
                    ComboboxItem { id: "m3a-cbx-ro-a", value: "a", label: "Alpha", "Alpha" }
                    ComboboxItem { id: "m3a-cbx-ro-b", value: "b", label: "Beta", "Beta" }
                }
            }

            // 1b. Combobox controlled accepting
            ComboboxRoot {
                id: "m3a-cbx-tw",
                value: Some(cbx_tw()),
                on_value_change: move |v: Option<String>| cbx_tw.set(v),
                items: vec![
                    ComboboxItemData::new("a", "Alpha", false),
                    ComboboxItemData::new("b", "Beta", false),
                ],
                ComboboxInput { id: "m3a-cbx-tw-in", style: "width: 120px; height: 24px;" }
                ComboboxTrigger { id: "m3a-cbx-tw-trig", style: "width: 28px; height: 24px;", "v" }
                ComboboxPopup {
                    ComboboxItem { id: "m3a-cbx-tw-b", value: "b", label: "Beta", "Beta" }
                }
            }

            // 2a. DateField ReadOnly rejecting
            DateFieldRoot {
                id: "m3a-df-ro",
                locale: CalendarLocale::EnUs,
                value: Some(df_ro()),
                on_value_change: move |v: Option<DateValue>| {
                    df_ro_proposed.write().push(fmt_opt_date(v));
                },
                DateFieldInput {
                    id: "m3a-df-ro-in",
                    name: Some("df_ro".to_string()),
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-df-ro-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 2b. DateField ReadOnly partial-digit entry preservation
            DateFieldRoot {
                id: "m3a-df-partial",
                locale: CalendarLocale::EnUs,
                value: Some(df_partial_ro()),
                on_value_change: move |v: Option<DateValue>| {
                    df_partial_proposed.write().push(fmt_opt_date(v));
                },
                DateFieldInput {
                    id: "m3a-df-partial-in",
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-df-partial-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 2c. DateField controlled accepting
            DateFieldRoot {
                id: "m3a-df-tw",
                locale: CalendarLocale::EnUs,
                value: Some(df_tw()),
                on_value_change: move |v: Option<DateValue>| df_tw.set(v),
                DateFieldInput {
                    id: "m3a-df-tw-in",
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-df-tw-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 3a. TimeField ReadOnly rejecting
            TimeFieldRoot {
                id: "m3a-tf-ro",
                locale: CalendarLocale::Iso,
                granularity: TimeGranularity::Minute,
                value: Some(tf_ro()),
                on_value_change: move |v: Option<TimeValue>| {
                    tf_ro_proposed.write().push(fmt_opt_time(v));
                },
                TimeFieldInput {
                    id: "m3a-tf-ro-in",
                    render_children: move |segs: Vec<TimeFieldSegmentItem>| rsx! {
                        for seg in segs {
                            TimeFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-tf-ro-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 3b. TimeField controlled accepting
            TimeFieldRoot {
                id: "m3a-tf-tw",
                locale: CalendarLocale::Iso,
                granularity: TimeGranularity::Minute,
                value: Some(tf_tw()),
                on_value_change: move |v: Option<TimeValue>| tf_tw.set(v),
                TimeFieldInput {
                    id: "m3a-tf-tw-in",
                    render_children: move |segs: Vec<TimeFieldSegmentItem>| rsx! {
                        for seg in segs {
                            TimeFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-tf-tw-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 4a. DateRangeField ReadOnly rejecting
            DateRangeFieldRoot {
                id: "m3a-drf-ro",
                locale: CalendarLocale::EnUs,
                value: Some(drf_ro()),
                on_value_change: move |v: DateValueRange| {
                    drf_ro_proposed.write().push(format!("{}..{}", fmt_opt_date(v.start), fmt_opt_date(v.end)));
                },
                DateRangeFieldInput {
                    kind: RangeFieldInputKind::Start,
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateRangeFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-drf-ro-start-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
                DateRangeFieldInput {
                    kind: RangeFieldInputKind::End,
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateRangeFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-drf-ro-end-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 4b. DateRangeField controlled accepting
            DateRangeFieldRoot {
                id: "m3a-drf-tw",
                locale: CalendarLocale::EnUs,
                value: Some(drf_tw()),
                on_value_change: move |v: DateValueRange| drf_tw.set(v),
                DateRangeFieldInput {
                    kind: RangeFieldInputKind::Start,
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateRangeFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-drf-tw-start-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 5a. TimeRangeField ReadOnly rejecting
            TimeRangeFieldRoot {
                id: "m3a-trf-ro",
                locale: CalendarLocale::Iso,
                granularity: TimeGranularity::Minute,
                value: Some(trf_ro()),
                on_value_change: move |v: TimeRange| {
                    trf_ro_proposed.write().push(format!("{}..{}", fmt_opt_time(v.start), fmt_opt_time(v.end)));
                },
                TimeRangeFieldInput {
                    kind: RangeFieldInputKind::Start,
                    render_children: move |segs: Vec<TimeFieldSegmentItem>| rsx! {
                        for seg in segs {
                            TimeRangeFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-trf-ro-start-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 5b. TimeRangeField controlled accepting
            TimeRangeFieldRoot {
                id: "m3a-trf-tw",
                locale: CalendarLocale::Iso,
                granularity: TimeGranularity::Minute,
                value: Some(trf_tw()),
                on_value_change: move |v: TimeRange| trf_tw.set(v),
                TimeRangeFieldInput {
                    kind: RangeFieldInputKind::Start,
                    render_children: move |segs: Vec<TimeFieldSegmentItem>| rsx! {
                        for seg in segs {
                            TimeRangeFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-trf-tw-start-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 6a. DatePicker ReadOnly rejecting
            DatePickerRoot {
                id: "m3a-dp-ro",
                locale: CalendarLocale::EnUs,
                value: Some(dp_ro()),
                on_value_change: move |v: Option<DateValue>| {
                    dp_ro_proposed.write().push(fmt_opt_date(v));
                },
                DatePickerInput {
                    id: "m3a-dp-ro-in",
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DatePickerSegment {
                                key: "{seg.index}",
                                id: format!("m3a-dp-ro-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
                DatePickerTrigger { id: "m3a-dp-ro-trig", "Cal" }
            }

            // 6b. DatePicker controlled accepting
            DatePickerRoot {
                id: "m3a-dp-tw",
                locale: CalendarLocale::EnUs,
                value: Some(dp_tw()),
                on_value_change: move |v: Option<DateValue>| dp_tw.set(v),
                DatePickerInput {
                    id: "m3a-dp-tw-in",
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DatePickerSegment {
                                key: "{seg.index}",
                                id: format!("m3a-dp-tw-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 7a. DateRangePicker ReadOnly rejecting
            DateRangePickerRoot {
                id: "m3a-drp-ro",
                locale: CalendarLocale::EnUs,
                value: Some(drp_ro()),
                on_value_change: move |v: DateValueRange| {
                    drp_ro_proposed.write().push(format!("{}..{}", fmt_opt_date(v.start), fmt_opt_date(v.end)));
                },
                DateRangePickerInput {
                    kind: RangeFieldInputKind::Start,
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateRangePickerSegment {
                                key: "{seg.index}",
                                id: format!("m3a-drp-ro-start-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 7b. DateRangePicker controlled accepting
            DateRangePickerRoot {
                id: "m3a-drp-tw",
                locale: CalendarLocale::EnUs,
                value: Some(drp_tw()),
                on_value_change: move |v: DateValueRange| drp_tw.set(v),
                DateRangePickerInput {
                    kind: RangeFieldInputKind::Start,
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateRangePickerSegment {
                                key: "{seg.index}",
                                id: format!("m3a-drp-tw-start-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn m3a_fm_ctl_02_pattern_b_read_only_rejection_partial_digits_and_two_way() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(M3aFmCtl02Scenario);
    drain_polls_and_resolve(&mut harness);

    // 1. Combobox: ReadOnly rejects "b" (proposes "b", signal & DOM stay at "a"/"Alpha"); TwoWay mutates
    click_and_pump(&mut harness, "#m3a-cbx-ro-trig");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m3a-cbx-ro-b");
    drain_polls_and_resolve(&mut harness);

    click_and_pump(&mut harness, "#m3a-cbx-tw-trig");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m3a-cbx-tw-b");
    drain_polls_and_resolve(&mut harness);

    // 2a. DateField ReadOnly rejecting ArrowUp on day
    focus_node(&mut harness, "#m3a-df-ro-seg-day");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);

    // 2b. DateField ReadOnly partial digit entry ("0" in month) preserves local draft without firing on_value_change
    focus_node(&mut harness, "#m3a-df-partial-seg-month");
    send_key_and_pump(&mut harness, Key::Character("0".into()), Code::Digit0);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let df_partial_month = base
            .get_node(harness.node("#m3a-df-partial-seg-month"))
            .unwrap();
        assert_eq!(
            df_partial_month.text_content().trim(),
            "0",
            "Partial digit '0' in DateField month must stay intact while focused under ReadOnly"
        );
        let probe = base.get_node(harness.node("#m3a-ctl02-probe")).unwrap();
        assert_eq!(probe.attr("data-df-partial-sig".into()), Some("none"));
        assert_eq!(probe.attr("data-df-partial-prop".into()), Some(""));
    }
    // Complete the month digits ("3" -> "03") while day/year stay placeholder -> still None, draft stays "03"
    send_key_and_pump(&mut harness, Key::Character("3".into()), Code::Digit3);
    drain_polls_and_resolve(&mut harness);

    // 2c. DateField TwoWay ArrowUp mutates caller signal
    focus_node(&mut harness, "#m3a-df-tw-seg-day");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);

    // 3. TimeField ReadOnly rejecting + TwoWay
    focus_node(&mut harness, "#m3a-tf-ro-seg-hour");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-tf-tw-seg-hour");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);

    // 4. DateRangeField ReadOnly rejecting + TwoWay
    focus_node(&mut harness, "#m3a-drf-ro-start-day");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-drf-tw-start-day");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);

    // 5. TimeRangeField ReadOnly rejecting + TwoWay
    focus_node(&mut harness, "#m3a-trf-ro-start-hour");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-trf-tw-start-hour");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);

    // 6. DatePicker ReadOnly rejecting + TwoWay
    focus_node(&mut harness, "#m3a-dp-ro-seg-day");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-dp-tw-seg-day");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);

    // 7. DateRangePicker ReadOnly rejecting + TwoWay
    focus_node(&mut harness, "#m3a-drp-ro-start-day");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-drp-tw-start-day");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    drain_polls_and_resolve(&mut harness);

    let base = harness.base();
    let probe = base.get_node(harness.node("#m3a-ctl02-probe")).unwrap();

    // Verify Combobox
    assert_eq!(probe.attr("data-cbx-ro-sig".into()), Some("a"));
    assert_eq!(probe.attr("data-cbx-ro-prop".into()), Some("b"));
    assert_eq!(probe.attr("data-cbx-tw-sig".into()), Some("b"));
    let cbx_in = base.get_node(harness.node("#m3a-cbx-ro-in")).unwrap();
    assert_eq!(cbx_in.attr("value".into()), Some("Alpha"));
    let cbx_hidden = base.get_node(harness.node("input[name='cbx_ro']")).unwrap();
    assert_eq!(cbx_hidden.attr("value".into()), Some("a"));

    // Verify DateField ReadOnly rejection + partial draft + TwoWay
    assert_eq!(probe.attr("data-df-ro-sig".into()), Some("2025-05-10"));
    assert_eq!(probe.attr("data-df-ro-prop".into()), Some("2025-05-11"));
    assert_eq!(probe.attr("data-df-tw-sig".into()), Some("2025-05-11"));
    let df_day = base.get_node(harness.node("#m3a-df-ro-seg-day")).unwrap();
    assert_eq!(df_day.text_content().trim(), "10");
    assert_eq!(probe.attr("data-df-partial-sig".into()), Some("none"));
    assert_eq!(probe.attr("data-df-partial-prop".into()), Some(""));
    let df_partial_month = base
        .get_node(harness.node("#m3a-df-partial-seg-month"))
        .unwrap();
    assert_eq!(
        df_partial_month.text_content().trim(),
        "03",
        "Completed partial segment '03' in DateField month must stay intact under ReadOnly while full DateValue is None"
    );

    // Verify TimeField
    assert_eq!(probe.attr("data-tf-ro-sig".into()), Some("09:30:00"));
    assert_eq!(probe.attr("data-tf-ro-prop".into()), Some("10:30:00"));
    assert_eq!(probe.attr("data-tf-tw-sig".into()), Some("10:30:00"));
    let tf_hour = base.get_node(harness.node("#m3a-tf-ro-seg-hour")).unwrap();
    assert_eq!(tf_hour.text_content().trim(), "09");

    // Verify DateRangeField
    assert_eq!(
        probe.attr("data-drf-ro-sig".into()),
        Some("2025-05-10..2025-05-20")
    );
    assert_eq!(
        probe.attr("data-drf-ro-prop".into()),
        Some("2025-05-11..2025-05-20")
    );
    assert_eq!(
        probe.attr("data-drf-tw-sig".into()),
        Some("2025-05-11..2025-05-20")
    );
    let drf_day = base
        .get_node(harness.node("#m3a-drf-ro-start-day"))
        .unwrap();
    assert_eq!(drf_day.text_content().trim(), "10");

    // Verify TimeRangeField
    assert_eq!(
        probe.attr("data-trf-ro-sig".into()),
        Some("09:00:00..17:00:00")
    );
    assert_eq!(
        probe.attr("data-trf-ro-prop".into()),
        Some("10:00:00..17:00:00")
    );
    assert_eq!(
        probe.attr("data-trf-tw-sig".into()),
        Some("10:00:00..17:00:00")
    );
    let trf_hour = base
        .get_node(harness.node("#m3a-trf-ro-start-hour"))
        .unwrap();
    assert_eq!(trf_hour.text_content().trim(), "09");

    // Verify DatePicker
    assert_eq!(probe.attr("data-dp-ro-sig".into()), Some("2025-05-10"));
    assert_eq!(probe.attr("data-dp-ro-prop".into()), Some("2025-05-11"));
    assert_eq!(probe.attr("data-dp-tw-sig".into()), Some("2025-05-11"));
    let dp_day = base.get_node(harness.node("#m3a-dp-ro-seg-day")).unwrap();
    assert_eq!(dp_day.text_content().trim(), "10");

    // Verify DateRangePicker
    assert_eq!(
        probe.attr("data-drp-ro-sig".into()),
        Some("2025-05-10..2025-05-20")
    );
    assert_eq!(
        probe.attr("data-drp-ro-prop".into()),
        Some("2025-05-11..2025-05-20")
    );
    assert_eq!(
        probe.attr("data-drp-tw-sig".into()),
        Some("2025-05-11..2025-05-20")
    );
    let drp_day = base
        .get_node(harness.node("#m3a-drp-ro-start-day"))
        .unwrap();
    assert_eq!(drp_day.text_content().trim(), "10");
}

/// FM-CTL-03 (M3-A): Composite `on_focus_out` across Combobox (Input -> Trigger -> Content/Item),
/// DateField (month -> day), DateRangeField (start -> end), DatePicker (segment -> trigger -> calendar),
/// plus `#5894` toggle safety.

#[component]
fn M3aAuditRegressionsScenario() -> Element {
    use monoxus_dom_forms::button::{Button, ButtonType};
    use monoxus_dom_select::combobox::{
        ComboboxPopup, ComboboxInput, ComboboxItem, ComboboxItemData, ComboboxRoot,
        ComboboxTrigger,
    };
    use monoxus_dom_datetime::date_field::{
        DateFieldInput, DateFieldRoot, DateFieldSegment, DateFieldSegmentItem,
    };
    use monoxus::foundation::date_time::CalendarLocale;

    let mut attach_df_focus_out = use_signal(|| false);
    let mut df_late_out = use_signal(|| 0_u32);
    let df_focus_out =
        attach_df_focus_out().then(|| EventHandler::new(move |_: FocusEvent| df_late_out += 1));

    let mut cbx_val = use_signal(|| Some("a".to_string()));
    let mut cbx_allow_change = use_signal(|| true);
    let mut cbx_proposed = use_signal(Vec::<String>::new);

    rsx! {
        div { style: "padding: 20px; display: flex; flex-direction: column; gap: 14px;",
            div {
                id: "m3a-audit-probe",
                "data-df-late-out": "{df_late_out()}",
                "data-df-attached": "{attach_df_focus_out()}",
                "data-cbx-val": "{cbx_val().unwrap_or_else(|| \"none\".to_string())}",
                "data-cbx-proposed": "{cbx_proposed.read().join(\",\")}",
            }
            button {
                id: "m3a-audit-ext",
                r#type: "button",
                style: "width: 90px; height: 28px;",
                "External"
            }
            button {
                id: "m3a-audit-enable-df-fo",
                r#type: "button",
                style: "width: 140px; height: 28px;",
                onclick: move |_| attach_df_focus_out.set(true),
                "Attach FocusOut"
            }

            // 1. DateFieldRoot starting with on_focus_out: None
            DateFieldRoot {
                id: "m3a-audit-df",
                locale: CalendarLocale::EnUs,
                on_focus_out: df_focus_out,
                DateFieldInput {
                    id: "m3a-audit-df-in",
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-audit-df-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 2. ComboboxRoot with ReadOnly controlled_value + uncontrolled input_value inside <form>
            form {
                id: "m3a-audit-cbx-form",
                button {
                    id: "m3a-audit-cbx-lock",
                    r#type: "button",
                    style: "width: 100px; height: 26px;",
                    onclick: move |_| cbx_allow_change.set(false),
                    "Reject Next"
                }
                ComboboxRoot {
                    id: "m3a-audit-cbx",
                    name: Some("audit_cbx".to_string()),
                    value: Some(cbx_val()),
                    items: vec![
                        ComboboxItemData::new("a", "Alpha", false),
                        ComboboxItemData::new("b", "Beta", false),
                    ],
                    on_value_change: move |next: Option<String>| {
                        cbx_proposed
                            .write()
                            .push(next.clone().unwrap_or_else(|| "none".to_string()));
                        if *cbx_allow_change.peek() {
                            cbx_val.set(next);
                        }
                    },
                    ComboboxInput {
                        id: "m3a-audit-cbx-in",
                        style: "width: 140px; height: 28px;",
                    }
                    ComboboxTrigger {
                        id: "m3a-audit-cbx-trig",
                        style: "width: 28px; height: 28px;",
                        "v"
                    }
                    ComboboxPopup {
                        ComboboxItem { id: "m3a-audit-cbx-a", value: "a", label: "Alpha", "Alpha" }
                        ComboboxItem { id: "m3a-audit-cbx-b", value: "b", label: "Beta", "Beta" }
                    }
                }
                Button {
                    id: "m3a-audit-cbx-reset".to_string(),
                    r#type: ButtonType::Reset,
                    style: "width: 80px; height: 26px;".to_string(),
                    "Reset"
                }
            }
        }
    }
}

#[test]
fn m3a_audit_regressions_date_field_late_focus_out_and_combobox_readonly_reset() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(M3aAuditRegressionsScenario);
    drain_polls_and_resolve(&mut harness);

    // 1. Toggle DateFieldRoot on_focus_out None -> Some(cb), then focus segment and leave
    click_and_pump(&mut harness, "#m3a-audit-enable-df-fo");
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-audit-df-seg-month");
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-audit-ext");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-audit-probe")).unwrap();
        assert_eq!(probe.attr("data-df-attached".into()), Some("true"));
        assert_eq!(
            probe.attr("data-df-late-out".into()),
            Some("1"),
            "DateFieldRoot toggling on_focus_out None -> Some must fire handler on focus exit"
        );
    }

    // 2. Combobox: accept selection "b" (uncontrolled input becomes "Beta"), then lock & reset form
    click_and_pump(&mut harness, "#m3a-audit-cbx-trig");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m3a-audit-cbx-b");
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let cbx_in = base.get_node(harness.node("#m3a-audit-cbx-in")).unwrap();
        assert_eq!(cbx_in.attr("value".into()), Some("Beta"));
        let probe = base.get_node(harness.node("#m3a-audit-probe")).unwrap();
        assert_eq!(probe.attr("data-cbx-val".into()), Some("b"));
    }

    click_and_pump(&mut harness, "#m3a-audit-cbx-lock");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m3a-audit-cbx-reset");
    advance_frame_and_pump(&mut harness, 0.016);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-audit-probe")).unwrap();
        assert_eq!(
            probe.attr("data-cbx-proposed".into()),
            Some("b,a"),
            "Form reset must propose mount-time baseline 'a' via on_value_change"
        );
        assert_eq!(
            probe.attr("data-cbx-val".into()),
            Some("b"),
            "Rejected ReadOnly reset must leave controlled signal at 'b'"
        );
        let hidden = base
            .get_node(harness.node("input[name='audit_cbx']"))
            .unwrap();
        assert_eq!(hidden.attr("value".into()), Some("b"));
        let cbx_in = base.get_node(harness.node("#m3a-audit-cbx-in")).unwrap();
        assert_eq!(
            cbx_in.attr("value".into()),
            Some("Beta"),
            "Rejected ReadOnly form reset must not overwrite uncontrolled ComboboxInput text to 'Alpha'"
        );
    }
}
