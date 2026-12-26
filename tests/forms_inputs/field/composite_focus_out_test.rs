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

#[component]
fn M3aFmCtl03Scenario() -> Element {
    use monoxus_dom_select::combobox::{
        ComboboxPopup, ComboboxInput, ComboboxItem, ComboboxRoot, ComboboxTrigger,
    };
    use monoxus_dom_datetime::date_field::{
        DateFieldInput, DateFieldRoot, DateFieldSegment, DateFieldSegmentItem,
    };
    use monoxus_dom_datetime::date_picker::{
        DatePickerContentStatic, DatePickerInput, DatePickerRoot, DatePickerSegment,
        DatePickerTrigger,
    };
    use monoxus_dom_datetime::date_range_field::{
        DateRangeFieldInput, DateRangeFieldRoot, DateRangeFieldSegment, RangeFieldInputKind,
    };
    use monoxus::foundation::date_time::CalendarLocale;

    let mut cbx_out = use_signal(|| 0_u32);
    let mut cbx_input_blur = use_signal(|| 0_u32);
    let mut df_out = use_signal(|| 0_u32);
    let mut drf_out = use_signal(|| 0_u32);
    let mut dp_out = use_signal(|| 0_u32);
    let mut dp_trig_blur = use_signal(|| 0_u32);
    let mut attach = use_signal(|| true);

    let cbx_fo = attach().then(|| EventHandler::new(move |_: FocusEvent| cbx_out += 1));
    let cbx_blur =
        attach().then(|| EventHandler::new(move |_: FocusEvent| cbx_input_blur += 1));
    let df_fo = attach().then(|| EventHandler::new(move |_: FocusEvent| df_out += 1));
    let drf_fo = attach().then(|| EventHandler::new(move |_: FocusEvent| drf_out += 1));
    let dp_fo = attach().then(|| EventHandler::new(move |_: FocusEvent| dp_out += 1));
    let dp_blur = attach().then(|| EventHandler::new(move |_: FocusEvent| dp_trig_blur += 1));

    rsx! {
        div { style: "padding: 20px; display: flex; flex-direction: column; gap: 14px;",
            div {
                id: "m3a-ctl03-probe",
                "data-cbx-out": "{cbx_out()}",
                "data-cbx-blur": "{cbx_input_blur()}",
                "data-df-out": "{df_out()}",
                "data-drf-out": "{drf_out()}",
                "data-dp-out": "{dp_out()}",
                "data-dp-trig-blur": "{dp_trig_blur()}",
                "data-attached": "{attach()}",
            }
            button {
                id: "m3a-ctl03-ext-btn",
                r#type: "button",
                style: "width: 90px; height: 28px;",
                "External"
            }
            button {
                id: "m3a-ctl03-toggle-5894",
                r#type: "button",
                style: "width: 120px; height: 28px;",
                onclick: move |_| attach.toggle(),
                "Toggle"
            }

            // 1. Combobox composite focus-out
            ComboboxRoot {
                id: "m3a-f-cbx",
                default_open: true,
                on_focus_out: cbx_fo,
                ComboboxInput {
                    id: "m3a-f-cbx-in",
                    on_blur: cbx_blur,
                    style: "width: 120px; height: 28px;",
                }
                ComboboxTrigger {
                    id: "m3a-f-cbx-trig",
                    style: "width: 28px; height: 28px;",
                    "v"
                }
                ComboboxPopup {
                    id: "m3a-f-cbx-content",
                    ComboboxItem {
                        id: "m3a-f-cbx-item-a",
                        value: "a",
                        tabindex: "0",
                        "Alpha"
                    }
                }
            }

            // 2. DateField composite focus-out (month -> day)
            DateFieldRoot {
                id: "m3a-f-df",
                locale: CalendarLocale::EnUs,
                on_focus_out: df_fo,
                DateFieldInput {
                    id: "m3a-f-df-in",
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-f-df-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 3. DateRangeField composite focus-out (start -> end)
            DateRangeFieldRoot {
                id: "m3a-f-drf",
                locale: CalendarLocale::EnUs,
                on_focus_out: drf_fo,
                DateRangeFieldInput {
                    kind: RangeFieldInputKind::Start,
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DateRangeFieldSegment {
                                key: "{seg.index}",
                                id: format!("m3a-f-drf-start-{}", seg.kind().as_data_segment()),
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
                                id: format!("m3a-f-drf-end-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }

            // 4. DatePicker composite focus-out (segment -> trigger -> calendar content)
            DatePickerRoot {
                id: "m3a-f-dp",
                locale: CalendarLocale::EnUs,
                on_focus_out: dp_fo,
                DatePickerInput {
                    id: "m3a-f-dp-in",
                    render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segs {
                            DatePickerSegment {
                                key: "{seg.index}",
                                id: format!("m3a-f-dp-seg-{}", seg.kind().as_data_segment()),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
                DatePickerTrigger {
                    id: "m3a-f-dp-trig",
                    on_blur: dp_blur,
                    style: "width: 48px; height: 28px;",
                    "Pick"
                }
                DatePickerContentStatic {
                    id: "m3a-f-dp-content",
                    button {
                        id: "m3a-f-dp-cal-cell",
                        r#type: "button",
                        style: "width: 32px; height: 28px;",
                        "15"
                    }
                }
            }
        }
    }
}

#[test]
fn m3a_fm_ctl_03_composite_focus_out_across_combobox_fields_and_pickers() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(M3aFmCtl03Scenario);
    drain_polls_and_resolve(&mut harness);

    // 1. Combobox: Input -> Trigger -> Item inside Content must NOT fire on_focus_out
    focus_node(&mut harness, "#m3a-f-cbx-in");
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-f-cbx-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-f-cbx-item-a");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-ctl03-probe")).unwrap();
        assert_eq!(
            probe.attr("data-cbx-out".into()),
            Some("0"),
            "Combobox internal Input -> Trigger -> Item move must not fire on_focus_out"
        );
        assert_eq!(probe.attr("data-cbx-blur".into()), Some("1"));
    }
    // Leave Combobox to external button -> fires on_focus_out once
    focus_node(&mut harness, "#m3a-ctl03-ext-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-ctl03-probe")).unwrap();
        assert_eq!(
            probe.attr("data-cbx-out".into()),
            Some("1"),
            "Leaving Combobox to external button must fire composite on_focus_out once"
        );
    }

    // 2. DateField: month -> day must NOT fire on_focus_out; leaving fires once
    focus_node(&mut harness, "#m3a-f-df-seg-month");
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-f-df-seg-day");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-ctl03-probe")).unwrap();
        assert_eq!(
            probe.attr("data-df-out".into()),
            Some("0"),
            "DateField month -> day move must not fire composite on_focus_out"
        );
    }
    focus_node(&mut harness, "#m3a-ctl03-ext-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-ctl03-probe")).unwrap();
        assert_eq!(
            probe.attr("data-df-out".into()),
            Some("1"),
            "Leaving DateField to external button must fire composite on_focus_out once"
        );
    }

    // 3. DateRangeField: start -> end must NOT fire on_focus_out; leaving fires once
    focus_node(&mut harness, "#m3a-f-drf-start-month");
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-f-drf-end-month");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-ctl03-probe")).unwrap();
        assert_eq!(
            probe.attr("data-drf-out".into()),
            Some("0"),
            "DateRangeField start -> end move must not fire composite on_focus_out"
        );
    }
    focus_node(&mut harness, "#m3a-ctl03-ext-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-ctl03-probe")).unwrap();
        assert_eq!(
            probe.attr("data-drf-out".into()),
            Some("1"),
            "Leaving DateRangeField to external button must fire composite on_focus_out once"
        );
    }

    // 4. DatePicker: segment -> trigger -> calendar must NOT fire on_focus_out; leaving fires once
    focus_node(&mut harness, "#m3a-f-dp-seg-month");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m3a-f-dp-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m3a-f-dp-cal-cell");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-ctl03-probe")).unwrap();
        assert_eq!(
            probe.attr("data-dp-out".into()),
            Some("0"),
            "DatePicker segment -> trigger -> calendar move must not fire composite on_focus_out"
        );
        assert_eq!(
            probe.attr("data-dp-trig-blur".into()),
            Some("1"),
            "DatePickerTrigger on_blur must fire when focus moves to calendar cell"
        );
    }
    focus_node(&mut harness, "#m3a-ctl03-ext-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-ctl03-probe")).unwrap();
        assert_eq!(
            probe.attr("data-dp-out".into()),
            Some("1"),
            "Leaving DatePicker to external button must fire composite on_focus_out once"
        );
    }

    // 5. Dioxus #5894 toggle safety Some <-> None across renders
    click_and_pump(&mut harness, "#m3a-ctl03-toggle-5894");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m3a-ctl03-toggle-5894");
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m3a-ctl03-probe")).unwrap();
        assert_eq!(probe.attr("data-attached".into()), Some("true"));
    }
}

/// FM-CTL-04 (M3-A): `DatePickerRoot` & `DateRangePickerRoot` `is_invalid_override: Some(true)`
/// emitting `data-invalid=""` and `aria-invalid="true"` on rendered segments/inputs, plus
/// `FieldRoot` / `FieldContext` wiring on `Combobox`, `DateField`, `DateRangeField`, `DatePicker`,
/// and `DateRangePicker`.
#[component]
fn M3aFmCtl04Scenario() -> Element {
    use monoxus_dom_select::combobox::{ComboboxInput, ComboboxRoot, ComboboxTrigger};
    use monoxus_dom_datetime::date_field::{
        DateFieldInput, DateFieldRoot, DateFieldSegment, DateFieldSegmentItem,
    };
    use monoxus_dom_datetime::date_picker::{DatePickerInput, DatePickerRoot, DatePickerSegment};
    use monoxus_dom_datetime::date_range_field::{
        DateRangeFieldInput, DateRangeFieldRoot, DateRangeFieldSegment, RangeFieldInputKind,
    };
    use monoxus_dom_datetime::date_range_picker::{
        DateRangePickerInput, DateRangePickerRoot, DateRangePickerSegment,
    };
    use monoxus::foundation::date_time::CalendarLocale;

    rsx! {
        div { style: "padding: 16px; display: flex; flex-direction: column; gap: 12px;",
            // 1. DatePickerRoot inside invalid FieldRoot
            FieldRoot {
                id: "m3a-inv-dp-fld",
                invalid: true,
                DatePickerRoot {
                    id: "m3a-inv-dp",
                    locale: CalendarLocale::EnUs,
                    DatePickerInput {
                        id: "m3a-inv-dp-in",
                        render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segs {
                                DatePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("m3a-inv-dp-seg-{}", seg.kind().as_data_segment()),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                }
                            }
                        }
                    }
                }
            }

            // 2. DateRangePickerRoot inside invalid FieldRoot
            FieldRoot {
                id: "m3a-inv-drp-fld",
                invalid: true,
                DateRangePickerRoot {
                    id: "m3a-inv-drp",
                    locale: CalendarLocale::EnUs,
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::Start,
                        id: "m3a-inv-drp-start-in",
                        render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segs {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("m3a-inv-drp-start-{}", seg.kind().as_data_segment()),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                }
                            }
                        }
                    }
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::End,
                        id: "m3a-inv-drp-end-in",
                        render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segs {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("m3a-inv-drp-end-{}", seg.kind().as_data_segment()),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                }
                            }
                        }
                    }
                }
            }

            // 3. Combobox inside FieldRoot + FieldControl
            FieldRoot {
                id: "m3a-fld-cbx",
                invalid: true,
                required: true,
                FieldControl {
                    FieldLabel { id: "m3a-lbl-cbx", "Fruit" }
                    ComboboxRoot {
                        id: "m3a-cbx-fld-root",
                        ComboboxInput { "data-probe": "m3a-cbx-fld-in" }
                        ComboboxTrigger { id: "m3a-cbx-fld-trig", "v" }
                    }
                }
                FieldDescription { id: "m3a-desc-cbx", "Pick a fruit" }
                FieldError { id: "m3a-err-cbx", "Fruit required" }
            }

            // 4. DateField inside FieldRoot
            FieldRoot {
                id: "m3a-fld-df",
                invalid: true,
                required: true,
                DateFieldRoot {
                    id: "m3a-df-fld-root",
                    locale: CalendarLocale::EnUs,
                    DateFieldInput {
                        id: "m3a-df-fld-in",
                        render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segs {
                                DateFieldSegment {
                                    key: "{seg.index}",
                                    id: format!("m3a-df-fld-seg-{}", seg.kind().as_data_segment()),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                }
                            }
                        }
                    }
                }
                FieldDescription { id: "m3a-desc-df", "Enter DOB" }
                FieldError { id: "m3a-err-df", "DOB invalid" }
            }

            // 5. DateRangeField inside FieldRoot
            FieldRoot {
                id: "m3a-fld-drf",
                invalid: true,
                DateRangeFieldRoot {
                    id: "m3a-drf-fld-root",
                    locale: CalendarLocale::EnUs,
                    DateRangeFieldInput {
                        kind: RangeFieldInputKind::Start,
                        id: "m3a-drf-fld-start-in",
                        render_children: move |segs: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segs {
                                DateRangeFieldSegment {
                                    key: "{seg.index}",
                                    id: format!("m3a-drf-fld-seg-{}", seg.kind().as_data_segment()),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                }
                            }
                        }
                    }
                }
                FieldDescription { id: "m3a-desc-drf", "Trip dates" }
                FieldError { id: "m3a-err-drf", "Invalid trip range" }
            }
        }
    }
}

#[test]
fn m3a_fm_ctl_04_picker_invalid_override_and_field_context_wiring() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(M3aFmCtl04Scenario);
    drain_polls_and_resolve(&mut harness);

    let base = harness.base();

    // 1. DatePickerRoot is_invalid_override: Some(true)
    for sel in [
        "#m3a-inv-dp-in",
        "#m3a-inv-dp-seg-month",
        "#m3a-inv-dp-seg-day",
        "#m3a-inv-dp-seg-year",
    ] {
        let node = base.get_node(harness.node(sel)).unwrap();
        assert_eq!(
            node.attr("data-invalid".into()),
            Some(""),
            "{sel} must emit data-invalid=\"\""
        );
        assert_eq!(
            node.attr("aria-invalid".into()),
            Some("true"),
            "{sel} must emit aria-invalid=\"true\""
        );
    }

    // 2. DateRangePickerRoot is_invalid_override: Some(true)
    for sel in [
        "#m3a-inv-drp-start-in",
        "#m3a-inv-drp-start-month",
        "#m3a-inv-drp-end-in",
        "#m3a-inv-drp-end-day",
    ] {
        let node = base.get_node(harness.node(sel)).unwrap();
        assert_eq!(
            node.attr("data-invalid".into()),
            Some(""),
            "{sel} must emit data-invalid=\"\""
        );
        assert_eq!(
            node.attr("aria-invalid".into()),
            Some("true"),
            "{sel} must emit aria-invalid=\"true\""
        );
    }

    // 3. Combobox inside FieldRoot + FieldControl
    let cbx_lbl = base.get_node(harness.node("#m3a-lbl-cbx")).unwrap();
    let cbx_in = base
        .get_node(harness.node("[data-probe='m3a-cbx-fld-in']"))
        .unwrap();
    let cbx_trig = base.get_node(harness.node("#m3a-cbx-fld-trig")).unwrap();
    assert_eq!(cbx_lbl.attr("for".into()), cbx_in.attr("id".into()));
    for node in [cbx_in, cbx_trig] {
        assert_eq!(node.attr("aria-invalid".into()), Some("true"));
        assert_eq!(node.attr("data-invalid".into()), Some(""));
        assert_eq!(node.attr("aria-required".into()), Some("true"));
        assert_eq!(
            node.attr("aria-describedby".into()),
            Some("m3a-desc-cbx m3a-err-cbx")
        );
    }

    // 4. DateField inside FieldRoot
    let df_in = base.get_node(harness.node("#m3a-df-fld-in")).unwrap();
    let df_seg = base
        .get_node(harness.node("#m3a-df-fld-seg-month"))
        .unwrap();
    assert_eq!(df_in.attr("aria-invalid".into()), Some("true"));
    assert_eq!(df_in.attr("data-invalid".into()), Some(""));
    assert_eq!(df_in.attr("aria-required".into()), Some("true"));
    assert_eq!(
        df_in.attr("aria-describedby".into()),
        Some("m3a-desc-df m3a-err-df")
    );
    assert_eq!(df_seg.attr("aria-invalid".into()), Some("true"));
    assert_eq!(df_seg.attr("data-invalid".into()), Some(""));

    // 5. DateRangeField inside FieldRoot
    let drf_root = base.get_node(harness.node("#m3a-drf-fld-root")).unwrap();
    let drf_seg = base
        .get_node(harness.node("#m3a-drf-fld-seg-month"))
        .unwrap();
    assert_eq!(drf_root.attr("aria-invalid".into()), Some("true"));
    assert_eq!(drf_root.attr("data-invalid".into()), Some(""));
    assert_eq!(
        drf_root.attr("aria-describedby".into()),
        Some("m3a-desc-drf m3a-err-drf")
    );
    assert_eq!(drf_seg.attr("aria-invalid".into()), Some("true"));
    assert_eq!(drf_seg.attr("data-invalid".into()), Some(""));
}
