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
fn M2bFmCtl04Scenario() -> Element {
    use monoxus_dom_forms::button::{Button, ButtonType};
    use monoxus_dom_forms::label::Label;
    use monoxus_dom_forms::otp_field::{OtpFieldInput, OtpFieldRoot};
    use monoxus_dom_forms::rating_group::{RatingGroupItem, RatingGroupRoot};
    use monoxus_dom_select::select::{
        SelectPopup, SelectPositioner, SelectItem, SelectPortal, SelectRoot, SelectTrigger, SelectValue,
    };
    use monoxus_dom_forms::slider::{SliderIndicator, SliderRoot, SliderThumb, SliderTrack, SliderValue};

    let mut slider_val = use_signal(|| 20.0_f64);
    let mut slider_reset_log = use_signal(Vec::<String>::new);
    let mut rating_focus_events = use_signal(Vec::<String>::new);

    rsx! {
        div { style: "padding: 24px; display: flex; flex-direction: column; gap: 18px;",
            div {
                id: "m2b-ctl04-probe",
                "data-slider-val": "{slider_val()}",
                "data-slider-reset-log": "{slider_reset_log.read().join(\",\")}",
                "data-rating-events": "{rating_focus_events.read().join(\",\")}",
            }
            button {
                id: "m2b-ctl04-outside",
                r#type: "button",
                style: "width: 90px; height: 28px;",
                "Outside"
            }

            // 1. SelectTrigger { id: "custom-sel" } + <label for="custom-sel"> + FieldRoot invalid/desc
            FieldRoot {
                id: "m2b-f-sel",
                invalid: true,
                FieldLabel { id: "m2b-l-sel", "Country" }
                SelectRoot {
                    id: "m2b-sel-custom-root",
                    SelectTrigger {
                        id: "custom-sel",
                        style: "width: 160px; height: 32px;",
                        SelectValue { placeholder: "Choose" }
                    }
                    SelectPortal {
                        SelectPositioner {
                    SelectPopup {
                            SelectItem { value: "kr", "Korea" }
                            SelectItem { value: "us", "USA" }
                        }
                }
                    }
                }
                FieldDescription { id: "m2b-d-sel", "Select country" }
                FieldError { id: "m2b-e-sel", "Country required" }
            }

            // 2a. OtpFieldRoot with GlobalAttributes ARIA forwarding to focusable <input>
            OtpFieldRoot {
                id: "m2b-pin-global-root",
                input_id: "m2b-pin-global-input",
                max_length: 4,
                "aria-invalid": "true",
                "aria-describedby": "pin-ext-desc",
                "aria-label": "OTP code",
                style: "width: 160px; height: 32px; display: flex;",
                OtpFieldInput { id: "m2b-pin-global-cell-0", index: 0, style: "width: 32px; height: 32px;" }
            }

            // 2b. OtpFieldRoot inside FieldRoot + FieldControl (auto-binds input id)
            FieldRoot {
                id: "m2b-f-pin",
                invalid: true,
                FieldControl {
                    FieldLabel { id: "m2b-l-pin", "Passcode" }
                    OtpFieldRoot {
                        id: "m2b-pin-field-root",
                        max_length: 4,
                        style: "width: 160px; height: 32px; display: flex;",
                        OtpFieldInput { id: "m2b-pin-field-cell-0", index: 0, style: "width: 32px; height: 32px;" }
                    }
                }
                FieldDescription { id: "m2b-d-pin", "4 digits" }
                FieldError { id: "m2b-e-pin", "Invalid code" }
            }

            // 3. Controlled SliderRoot inside <form> + FieldRoot: required + reset baseline + FieldControl thumb 0
            form {
                id: "m2b-slider-form",
                button {
                    id: "m2b-slider-set-75",
                    r#type: "button",
                    style: "width: 90px; height: 24px;",
                    onclick: move |_| slider_val.set(75.0),
                    "Set 75"
                }
                FieldRoot {
                    id: "m2b-f-slider",
                    invalid: true,
                    FieldControl {
                        Label { id: "m2b-l-slider", "Volume" }
                        SliderRoot {
                            id: "m2b-slider-root",
                            name: Some("vol".to_string()),
                            required: true,
                            value: SliderValue::Single(slider_val()),
                            default_value: SliderValue::Single(5.0),
                            on_value_change: move |v: SliderValue| {
                                let first = v.to_vec().first().copied().unwrap_or(0.0);
                                slider_reset_log.write().push(first.to_string());
                            },
                            style: "width: 200px; height: 32px;",
                            SliderTrack {
                                style: "width: 200px; height: 8px;",
                                SliderIndicator {}
                            }
                            SliderThumb {
                                index: 0,
                                "data-probe": "m2b-slider-thumb0",
                                style: "width: 20px; height: 20px;",
                            }
                        }
                    }
                    FieldDescription { id: "m2b-d-slider", "Adjust volume" }
                    FieldError { id: "m2b-e-slider", "Volume error" }
                }
                Button {
                    id: "m2b-slider-reset-btn".to_string(),
                    r#type: ButtonType::Reset,
                    style: "width: 80px; height: 24px;".to_string(),
                    "Reset"
                }
            }

            // 4. RatingGroup inside FieldRoot: ARIA/data-invalid/FieldLabel + focus/blur
            FieldRoot {
                id: "m2b-f-rg",
                invalid: true,
                FieldLabel { id: "m2b-l-rg", "Score" }
                RatingGroupRoot {
                    "data-probe": "m2b-rg-root",
                    on_focus: move |_| rating_focus_events.write().push("focus".to_string()),
                    on_blur: move |_| rating_focus_events.write().push("blur".to_string()),
                    style: "width: 140px; height: 28px;",
                    RatingGroupItem { id: "m2b-rg-item-0", index: 0, "★" }
                    RatingGroupItem { id: "m2b-rg-item-1", index: 1, "★" }
                }
                FieldDescription { id: "m2b-d-rg", "Rate 1-5" }
                FieldError { id: "m2b-e-rg", "Score required" }
            }
        }
    }
}

#[test]
fn m2b_fm_ctl_04_select_trigger_id_otp_field_aria_slider_required_reset_and_rating_group() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(M2bFmCtl04Scenario);
    advance_frame_and_pump(&mut harness, 0.016);
    drain_polls_and_resolve(&mut harness);

    // 1. SelectTrigger { id: "custom-sel" }: label pairing, Field ARIA, placement, Escape focus restore, outside dismiss
    {
        let base = harness.base();
        let trig = base.get_node(harness.node("#custom-sel")).unwrap();
        let lbl = base.get_node(harness.node("#m2b-l-sel")).unwrap();
        assert_eq!(lbl.attr("for".into()), Some("custom-sel"));
        assert_eq!(trig.attr("aria-invalid".into()), Some("true"));
        assert_eq!(trig.attr("data-invalid".into()), Some(""));
        assert_eq!(
            trig.attr("aria-describedby".into()),
            Some("m2b-d-sel m2b-e-sel")
        );
        assert_eq!(trig.attr("aria-labelledby".into()), Some("m2b-l-sel"));
    }
    // Clicking <label for="custom-sel"> activates/opens the trigger
    click_and_pump(&mut harness, "#m2b-l-sel");
    advance_frame_and_pump(&mut harness, 0.03);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let trig = base.get_node(harness.node("#custom-sel")).unwrap();
        assert_eq!(
            trig.attr("data-state".into()),
            Some("open"),
            "Clicking <label for=\"custom-sel\"> must activate #custom-sel"
        );
        let content = base.get_node(harness.node("[role='listbox']")).unwrap();
        assert_eq!(content.attr("data-state".into()), Some("open"));
        assert!(content.attr("data-side".into()).is_some());
    }
    // Escape closes and restores focus to #custom-sel
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.016);
    }
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let trig = base.get_node(harness.node("#custom-sel")).unwrap();
        assert_eq!(trig.attr("data-state".into()), Some("closed"));
    }
    assert_native_focus_id(&harness, "custom-sel");

    // Re-open and click outside to verify dismiss boundary recognizes #custom-sel
    click_and_pump(&mut harness, "#custom-sel");
    advance_frame_and_pump(&mut harness, 0.03);
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m2b-ctl04-outside");
    advance_frame_and_pump(&mut harness, 0.03);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let trig = base.get_node(harness.node("#custom-sel")).unwrap();
        assert_eq!(trig.attr("data-state".into()), Some("closed"));
    }

    // 2a. OtpField GlobalAttributes ARIA forwarding to focusable <input> + data-invalid across parts
    focus_node(&mut harness, "#m2b-pin-global-input");
    drain_polls_and_resolve(&mut harness);
    assert_native_focus_id(&harness, "m2b-pin-global-input");
    {
        let base = harness.base();
        let pin_root = base.get_node(harness.node("#m2b-pin-global-root")).unwrap();
        let otp_field = base
            .get_node(harness.node("#m2b-pin-global-input"))
            .unwrap();
        let pin_cell = base
            .get_node(harness.node("#m2b-pin-global-cell-0"))
            .unwrap();
        assert_eq!(otp_field.attr("aria-invalid".into()), Some("true"));
        assert_eq!(
            otp_field.attr("aria-describedby".into()),
            Some("pin-ext-desc")
        );
        assert_eq!(otp_field.attr("aria-label".into()), Some("OTP code"));
        assert_eq!(otp_field.attr("data-invalid".into()), Some(""));
        assert_eq!(pin_root.attr("data-invalid".into()), Some(""));
        assert_eq!(pin_cell.attr("data-invalid".into()), Some(""));
        // Must NOT leave aria-invalid/aria-describedby duplicated on outer wrapper div
        assert_eq!(pin_root.attr("aria-invalid".into()), None);
        assert_eq!(pin_root.attr("aria-describedby".into()), None);
    }

    // 2b. OtpField inside FieldControl auto-binds input id to FieldControl::control_id
    {
        let base = harness.base();
        let lbl = base.get_node(harness.node("#m2b-l-pin")).unwrap();
        let otp_field = base
            .get_node(harness.node("#m2b-pin-field-root input"))
            .unwrap();
        let pin_cell = base
            .get_node(harness.node("#m2b-pin-field-cell-0"))
            .unwrap();
        assert_eq!(lbl.attr("for".into()), otp_field.attr("id".into()));
        assert_eq!(otp_field.attr("aria-invalid".into()), Some("true"));
        assert_eq!(
            otp_field.attr("aria-describedby".into()),
            Some("m2b-d-pin m2b-e-pin")
        );
        assert_eq!(otp_field.attr("data-invalid".into()), Some(""));
        assert_eq!(pin_cell.attr("data-invalid".into()), Some(""));
    }

    // 3. Slider required + FieldControl thumb-0 binding + omit aria-required + controlled reset baseline
    {
        let base = harness.base();
        let slider_root = base.get_node(harness.node("#m2b-slider-root")).unwrap();
        let thumb = base
            .get_node(harness.node("[data-probe='m2b-slider-thumb0']"))
            .unwrap();
        let lbl = base.get_node(harness.node("#m2b-l-slider")).unwrap();
        let hidden = base.get_node(harness.node("input[name='vol']")).unwrap();

        assert_eq!(lbl.attr("for".into()), thumb.attr("id".into()));
        assert_eq!(slider_root.attr("data-required".into()), Some(""));
        assert_eq!(slider_root.attr("data-invalid".into()), Some(""));
        assert_eq!(thumb.attr("data-required".into()), Some(""));
        assert_eq!(thumb.attr("data-invalid".into()), Some(""));
        assert_eq!(thumb.attr("aria-invalid".into()), Some("true"));
        assert_eq!(
            thumb.attr("aria-describedby".into()),
            Some("m2b-d-slider m2b-e-slider")
        );
        assert_eq!(
            thumb.attr("aria-required".into()),
            None,
            "role=\"slider\" must omit disallowed aria-required per WAI-ARIA 1.2"
        );
        assert!(
            hidden.attr("required".into()).is_some(),
            "HiddenFormInputs must receive required attribute"
        );
    }
    // Mutate controlled slider to 75.0, then reset form -> must emit mount-time 20.0
    click_and_pump(&mut harness, "#m2b-slider-set-75");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m2b-slider-reset-btn");
    advance_frame_and_pump(&mut harness, 0.016);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-ctl04-probe")).unwrap();
        assert_eq!(
            probe.attr("data-slider-reset-log".into()),
            Some("20"),
            "Controlled SliderRoot form reset must emit mount-time 20 (not default_value 5 or mutated 75)"
        );
    }

    // 4. RatingGroup inside FieldRoot: ARIA/data-invalid/FieldLabel + focus/blur
    {
        let base = harness.base();
        let rg_root = base
            .get_node(harness.node("[data-probe='m2b-rg-root']"))
            .unwrap();
        let rg_item = base.get_node(harness.node("#m2b-rg-item-0")).unwrap();
        let lbl = base.get_node(harness.node("#m2b-l-rg")).unwrap();
        assert_eq!(lbl.attr("for".into()), rg_root.attr("id".into()));
        assert_eq!(rg_root.attr("aria-invalid".into()), Some("true"));
        assert_eq!(rg_root.attr("data-invalid".into()), Some(""));
        assert_eq!(
            rg_root.attr("aria-describedby".into()),
            Some("m2b-d-rg m2b-e-rg")
        );
        assert_eq!(rg_item.attr("data-invalid".into()), Some(""));
    }
    focus_node(&mut harness, "[data-probe='m2b-rg-root']");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m2b-ctl04-outside");
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-ctl04-probe")).unwrap();
        assert_eq!(probe.attr("data-rating-events".into()), Some("focus,blur"));
    }
}

// -------------------------------------------------------------------------
// Wave M3 Slice M3-A Failure-Mode Gates (FM-CTL-02, FM-CTL-03, FM-CTL-04)
// -------------------------------------------------------------------------
