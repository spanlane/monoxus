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
fn M2bSelectControlledScenario() -> Element {
    use monoxus_dom_forms::button::{Button, ButtonType};
    use monoxus_dom_select::select::{
        SelectItem, SelectPopup, SelectPositioner, SelectRoot, SelectTrigger, SelectValue,
    };

    let mut rejected_log = use_signal(Vec::<String>::new);
    let mut accepted_val = use_signal(|| "a".to_string());
    let mut form_val = use_signal(|| "a".to_string());
    let mut form_reset_log = use_signal(Vec::<String>::new);

    rsx! {
        div { style: "padding: 16px; display: flex; flex-direction: column; gap: 12px;",
            div {
                id: "m2b-sel-probe",
                "data-rejected": "{rejected_log.read().join(\",\")}",
                "data-accepted": "{accepted_val()}",
                "data-form-val": "{form_val()}",
                "data-form-reset-log": "{form_reset_log.read().join(\",\")}",
            }

            // 1. Rejecting controlled parent: always pinned to Some("a")
            SelectRoot {
                id: "m2b-sel-reject",
                name: Some("reject_sel".to_string()),
                value: Some("a".to_string()),
                items: Some(vec![
                    monoxus_dom_select::select::SelectItemData::new("a", "Alpha", false),
                    monoxus_dom_select::select::SelectItemData::new("b", "Beta", false),
                ]),
                on_value_change: move |v: Option<String>| {
                    rejected_log.write().push(v.unwrap_or_else(|| "none".to_string()));
                },
                SelectTrigger {
                    id: "m2b-sel-reject-trig",
                    style: "width: 140px; height: 30px;",
                    SelectValue { id: "m2b-sel-reject-val", placeholder: "Pick" }
                }
                SelectPopup {
                    SelectItem { "data-probe": "m2b-sel-reject-a", value: "a", text: "Alpha", "Alpha" }
                    SelectItem { "data-probe": "m2b-sel-reject-b", value: "b", text: "Beta", "Beta" }
                }
            }

            // 2. Accepting controlled parent with synchronous reset button
            button {
                id: "m2b-sel-accept-reset-btn",
                r#type: "button",
                style: "width: 100px; height: 24px;",
                onclick: move |_| accepted_val.set("a".to_string()),
                "Reset A"
            }
            SelectRoot {
                id: "m2b-sel-accept",
                name: Some("accept_sel".to_string()),
                value: Some(accepted_val()),
                items: Some(vec![
                    monoxus_dom_select::select::SelectItemData::new("a", "Alpha", false),
                    monoxus_dom_select::select::SelectItemData::new("b", "Beta", false),
                ]),
                on_value_change: move |v: Option<String>| {
                    if let Some(next) = v {
                        accepted_val.set(next);
                    }
                },
                SelectTrigger {
                    id: "m2b-sel-accept-trig",
                    style: "width: 140px; height: 30px;",
                    SelectValue { id: "m2b-sel-accept-val", placeholder: "Pick" }
                }
                SelectPopup {
                    SelectItem { "data-probe": "m2b-sel-accept-a", value: "a", text: "Alpha", "Alpha" }
                    SelectItem { "data-probe": "m2b-sel-accept-b", value: "b", text: "Beta", "Beta" }
                }
            }

            // 3. Controlled empty multiple values: Some(vec![]) must NOT fall back to default_values
            SelectRoot {
                id: "m2b-sel-empty-multi",
                mode: monoxus_dom_select::select::SelectMode::Multiple,
                name: Some("multi_sel".to_string()),
                values: Some(Vec::new()),
                default_values: Some(vec!["a".to_string()]),
                SelectTrigger {
                    id: "m2b-sel-empty-multi-trig",
                    style: "width: 140px; height: 30px;",
                    SelectValue { id: "m2b-sel-empty-multi-val", placeholder: "Empty" }
                }
                SelectPositioner {
                    force_mount: true,
                    SelectPopup {
                        SelectItem { "data-probe": "m2b-sel-empty-multi-a", value: "a", text: "Alpha", "Alpha" }
                    }
                }
            }

            // 4. Controlled form reset baseline frozen at mount ("a"), even after parent updates to "b"
            form {
                id: "m2b-sel-form",
                button {
                    id: "m2b-sel-form-set-b",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| form_val.set("b".to_string()),
                    "Set B"
                }
                SelectRoot {
                    id: "m2b-sel-form-root",
                    name: Some("form_sel".to_string()),
                    value: Some(form_val()),
                    default_value: Some("c".to_string()),
                    on_value_change: move |v: Option<String>| {
                        // Deliberately reject reset mutation to verify controlled state stays untouched
                        form_reset_log.write().push(v.unwrap_or_else(|| "none".to_string()));
                    },
                    SelectTrigger {
                        id: "m2b-sel-form-trig",
                        style: "width: 140px; height: 30px;",
                        SelectValue { id: "m2b-sel-form-val", placeholder: "Pick" }
                    }
                    SelectPopup {
                        SelectItem { value: "a", text: "Alpha", "Alpha" }
                        SelectItem { value: "b", text: "Beta", "Beta" }
                        SelectItem { value: "c", text: "Gamma", "Gamma" }
                    }
                }
                Button {
                    id: "m2b-sel-form-reset".to_string(),
                    r#type: ButtonType::Reset,
                    style: "width: 80px; height: 24px;".to_string(),
                    "Reset"
                }
            }
        }
    }
}

#[test]
fn m2b_fm_ctl_01_select_controlled_rejection_empty_values_and_zero_lag() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(M2bSelectControlledScenario);
    drain_polls_and_resolve(&mut harness);

    // 3. Verify controlled empty multiple initialized empty (not ["a"] from default_values)
    {
        let base = harness.base();
        let trig = base
            .get_node(harness.node("#m2b-sel-empty-multi-trig"))
            .unwrap();
        assert_eq!(trig.attr("data-placeholder".into()), Some("true"));
        let item_a = base
            .get_node(harness.node("[data-probe='m2b-sel-empty-multi-a']"))
            .unwrap();
        assert_eq!(item_a.attr("aria-selected".into()), Some("false"));
        let hidden = base
            .get_node(harness.node("input[name='multi_sel']"))
            .unwrap();
        assert_eq!(hidden.attr("value".into()), Some(""));
    }

    // 1. Rejecting parent: open dropdown, click "b", verify callback fired & zero DOM desync
    click_and_pump(&mut harness, "#m2b-sel-reject-trig");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "[data-probe='m2b-sel-reject-b']");
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-sel-probe")).unwrap();
        assert_eq!(probe.attr("data-rejected".into()), Some("b"));
        let val_node = base.get_node(harness.node("#m2b-sel-reject-val")).unwrap();
        assert_eq!(val_node.text_content().trim(), "Alpha");
        let hidden = base
            .get_node(harness.node("input[name='reject_sel']"))
            .unwrap();
        assert_eq!(
            hidden.attr("value".into()),
            Some("a"),
            "Rejecting controlled SelectRoot must keep hidden input at 'a'"
        );
        let trig = base.get_node(harness.node("#m2b-sel-reject-trig")).unwrap();
        assert_eq!(trig.attr("data-state".into()), Some("closed"));
    }
    // Re-open rejecting select and verify aria-selected is still on 'a', not 'b'
    click_and_pump(&mut harness, "#m2b-sel-reject-trig");
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let item_a = base
            .get_node(harness.node("[data-probe='m2b-sel-reject-a']"))
            .unwrap();
        let item_b = base
            .get_node(harness.node("[data-probe='m2b-sel-reject-b']"))
            .unwrap();
        assert_eq!(item_a.attr("aria-selected".into()), Some("true"));
        assert_eq!(item_b.attr("aria-selected".into()), Some("false"));
    }

    // 2. Accepting parent: "a" -> "b" -> "a" synchronously with zero 1-frame reset lag
    click_and_pump(&mut harness, "#m2b-sel-accept-trig");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "[data-probe='m2b-sel-accept-b']");
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let val_node = base.get_node(harness.node("#m2b-sel-accept-val")).unwrap();
        assert_eq!(val_node.text_content().trim(), "Beta");
        let hidden = base
            .get_node(harness.node("input[name='accept_sel']"))
            .unwrap();
        assert_eq!(hidden.attr("value".into()), Some("b"));
    }
    click_and_pump(&mut harness, "#m2b-sel-accept-reset-btn");
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let val_node = base.get_node(harness.node("#m2b-sel-accept-val")).unwrap();
        assert_eq!(
            val_node.text_content().trim(),
            "Alpha",
            "Synchronous render-time sync must reflect reset back to 'a' immediately"
        );
        let hidden = base
            .get_node(harness.node("input[name='accept_sel']"))
            .unwrap();
        assert_eq!(hidden.attr("value".into()), Some("a"));
    }

    // 4. Controlled form reset baseline frozen at mount ("a") and controlled signal untouched on reject
    click_and_pump(&mut harness, "#m2b-sel-form-set-b");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m2b-sel-form-reset");
    advance_frame_and_pump(&mut harness, 0.016);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-sel-probe")).unwrap();
        assert_eq!(
            probe.attr("data-form-reset-log".into()),
            Some("a"),
            "Controlled SelectRoot form reset must emit mount-time 'a' (not default_value 'c' or mutated 'b')"
        );
        let hidden = base
            .get_node(harness.node("input[name='form_sel']"))
            .unwrap();
        assert_eq!(
            hidden.attr("value".into()),
            Some("b"),
            "Controlled SelectRoot form reset must not mutate internal signal when parent rejects"
        );
    }
}

/// Helper probing `SliderRuntime::focused_thumb` inside consumer `SliderThumb::on_blur`.
#[component]
fn SliderBlurOrderThumb(
    index: usize,
    id: String,
    mut blur_saw_none: Signal<Option<bool>>,
    attach_blur: bool,
) -> Element {
    use monoxus_dom_forms::slider::{SliderThumb, use_slider_context};
    let slider_ctx = use_slider_context();
    let on_blur = attach_blur.then(|| {
        EventHandler::new(move |_: FocusEvent| {
            let is_none = slider_ctx.0.focused_thumb.peek().is_none();
            blur_saw_none.set(Some(is_none));
        })
    });
    rsx! {
        SliderThumb {
            index,
            id,
            on_blur,
            style: "width: 24px; height: 24px;",
        }
    }
}

/// Helper probing `OtpFieldRuntime::is_focused` inside consumer `OtpFieldRoot::on_blur`.
#[component]
fn PinBlurObserver(
    mut blur_saw_unfocused: Signal<Option<bool>>,
    mut attach_blur: Signal<bool>,
) -> Element {
    use monoxus_dom_forms::otp_field::{OtpFieldInput, OtpFieldRoot, try_use_otp_field_context};

    // Inner bridge reading OtpFieldContext into a CopyValue accessible from root's on_blur
    #[component]
    fn CapturePinCtx(
        mut rt_slot: Signal<Option<monoxus_dom_forms::otp_field::OtpFieldRuntime>>,
    ) -> Element {
        let ctx = try_use_otp_field_context();
        if let Some(c) = ctx
            && rt_slot.peek().is_none()
        {
            rt_slot.set(Some(c.runtime));
        }
        rsx! {}
    }

    let rt_slot = use_signal(|| None::<monoxus_dom_forms::otp_field::OtpFieldRuntime>);
    let on_blur = attach_blur().then(|| {
        EventHandler::new(move |_: FocusEvent| {
            let unfocused = rt_slot
                .peek()
                .as_ref()
                .is_some_and(|rt| !*rt.is_focused.peek());
            blur_saw_unfocused.set(Some(unfocused));
        })
    });

    rsx! {
        OtpFieldRoot {
            id: "m2b-pin-blur-root",
            input_id: "m2b-pin-blur-input",
            max_length: 4,
            on_blur,
            style: "width: 160px; height: 32px; display: flex;",
            CapturePinCtx { rt_slot }
            OtpFieldInput { index: 0, style: "width: 32px; height: 32px;" }
            OtpFieldInput { index: 1, style: "width: 32px; height: 32px;" }
        }
    }
}

/// FM-CTL-03 (M2-B): Internal-first blur ordering on SliderThumb & OtpFieldRoot,
/// composite `on_focus_out` on multi-thumb Slider & portaled Select, and `#5894` toggle safety.
#[component]
fn M2bBlurAndCompositeFocusScenario() -> Element {
    use monoxus_dom_forms::rating_group::{RatingGroupItem, RatingGroupRoot};
    use monoxus_dom_select::select::{
        SelectPopup, SelectPositioner, SelectItem, SelectPortal, SelectRoot, SelectTrigger, SelectValue,
    };
    use monoxus_dom_forms::slider::{SliderIndicator, SliderRoot, SliderTrack, SliderValue};

    let slider_blur_saw_none = use_signal(|| None::<bool>);
    let pin_blur_saw_unfocused = use_signal(|| None::<bool>);
    let mut slider_focus_outs = use_signal(|| 0_u32);
    let mut select_focus_outs = use_signal(|| 0_u32);
    let mut attach_handlers = use_signal(|| true);

    let slider_focus_out = attach_handlers().then(|| {
        EventHandler::new(move |_: FocusEvent| {
            slider_focus_outs += 1;
        })
    });
    let select_focus_out = attach_handlers().then(|| {
        EventHandler::new(move |_: FocusEvent| {
            select_focus_outs += 1;
        })
    });
    let generic_blur = attach_handlers().then(|| EventHandler::new(move |_: FocusEvent| {}));
    let generic_focus = attach_handlers().then(|| EventHandler::new(move |_: FocusEvent| {}));

    rsx! {
        div { style: "padding: 20px; display: flex; flex-direction: column; gap: 16px;",
            div {
                id: "m2b-blur-probe",
                "data-slider-blur-none": "{slider_blur_saw_none():?}",
                "data-pin-blur-unfocused": "{pin_blur_saw_unfocused():?}",
                "data-slider-focus-out": "{slider_focus_outs()}",
                "data-select-focus-out": "{select_focus_outs()}",
                "data-attached": "{attach_handlers()}",
            }
            button {
                id: "m2b-ext-btn",
                r#type: "button",
                style: "width: 90px; height: 28px;",
                "External"
            }
            button {
                id: "m2b-toggle-5894",
                r#type: "button",
                style: "width: 120px; height: 28px;",
                onclick: move |_| attach_handlers.toggle(),
                "Toggle Handlers"
            }

            // Multi-thumb Slider with composite focus-out + internal-first thumb blur
            SliderRoot {
                id: "m2b-slider-multi",
                default_value: SliderValue::Multiple(vec![20.0, 80.0]),
                on_focus_out: slider_focus_out,
                style: "width: 240px; height: 32px;",
                SliderTrack {
                    style: "width: 240px; height: 8px;",
                    SliderIndicator {}
                }
                SliderBlurOrderThumb {
                    index: 0,
                    id: "m2b-slider-thumb-0".to_string(),
                    blur_saw_none: slider_blur_saw_none,
                    attach_blur: attach_handlers(),
                }
                SliderBlurOrderThumb {
                    index: 1,
                    id: "m2b-slider-thumb-1".to_string(),
                    blur_saw_none: use_signal(|| None::<bool>),
                    attach_blur: attach_handlers(),
                }
            }

            // OtpField internal-first blur order
            PinBlurObserver {
                blur_saw_unfocused: pin_blur_saw_unfocused,
                attach_blur: attach_handlers,
            }

            // Portaled Select composite focus-out
            SelectRoot {
                id: "m2b-select-comp",
                on_focus_out: select_focus_out,
                SelectTrigger {
                    id: "m2b-select-comp-trig",
                    on_blur: generic_blur,
                    on_focus: generic_focus,
                    style: "width: 140px; height: 30px;",
                    SelectValue { placeholder: "Open" }
                }
                SelectPortal {
                    SelectPositioner {
                        align_item_with_trigger: false,
                        SelectPopup {
                        SelectItem { id: "m2b-select-comp-a", value: "a", "Alpha" }
                        SelectItem { id: "m2b-select-comp-b", value: "b", "Beta" }
                    }
                }
                }
            }

            // RatingGroup #5894 toggle target
            RatingGroupRoot {
                id: "m2b-rg-5894",
                on_blur: generic_blur,
                on_focus: generic_focus,
                RatingGroupItem { index: 0, "★" }
            }
        }
    }
}

#[test]
fn m2b_fm_ctl_03_blur_order_composite_focus_out_and_5894() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(M2bBlurAndCompositeFocusScenario);
    drain_polls_and_resolve(&mut harness);

    // 1. Multi-thumb Slider: thumb 0 -> thumb 1 must NOT fire on_focus_out,
    //    and thumb 0 on_blur must observe focused_thumb == None already!
    focus_node(&mut harness, "#m2b-slider-thumb-0");
    drain_polls_and_resolve(&mut harness);
    focus_node(&mut harness, "#m2b-slider-thumb-1");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-blur-probe")).unwrap();
        assert_eq!(
            probe.attr("data-slider-blur-none".into()),
            Some("Some(true)"),
            "SliderThumb consumer on_blur must run AFTER runtime.focused_thumb.set(None)"
        );
        assert_eq!(
            probe.attr("data-slider-focus-out".into()),
            Some("0"),
            "Moving focus between Slider thumbs must not fire on_focus_out"
        );
    }

    // Leave Slider to external button -> on_focus_out fires once
    click_and_pump(&mut harness, "#m2b-ext-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-blur-probe")).unwrap();
        assert_eq!(probe.attr("data-slider-focus-out".into()), Some("1"));
    }

    // 2. OtpFieldRoot: focus input then blur to external button -> consumer on_blur sees is_focused == false
    focus_node(&mut harness, "#m2b-pin-blur-input");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m2b-ext-btn");
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-blur-probe")).unwrap();
        assert_eq!(
            probe.attr("data-pin-blur-unfocused".into()),
            Some("Some(true)"),
            "OtpFieldRoot consumer on_blur must run AFTER runtime.handle_blur()"
        );
    }

    // 3. Portaled Select: opening listbox moves focus to portaled content -> must NOT fire on_focus_out
    click_and_pump(&mut harness, "#m2b-select-comp-trig");
    advance_frame_and_pump(&mut harness, 0.03);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-blur-probe")).unwrap();
        assert_eq!(
            probe.attr("data-select-focus-out".into()),
            Some("0"),
            "Opening Select listbox must not fire false composite on_focus_out"
        );
    }
    // Moving focus out of the portaled listbox to external button fires on_focus_out once
    focus_node(&mut harness, "#m2b-ext-btn");
    advance_frame_and_pump(&mut harness, 0.03);
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-blur-probe")).unwrap();
        assert_eq!(
            probe.attr("data-select-focus-out".into()),
            Some("1"),
            "Leaving Select to external button must fire composite on_focus_out once"
        );
    }

    // Close Select before #5894 handler toggle so modal outside-click shield does not consume the first click
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);

    // 4. Dioxus #5894 toggle Some <-> None across renders on all 4 M2-B controls -> zero panic
    click_and_pump(&mut harness, "#m2b-toggle-5894");
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#m2b-toggle-5894");
    drain_polls_and_resolve(&mut harness);
    {
        let base = harness.base();
        let probe = base.get_node(harness.node("#m2b-blur-probe")).unwrap();
        assert_eq!(probe.attr("data-attached".into()), Some("true"));
    }
}
