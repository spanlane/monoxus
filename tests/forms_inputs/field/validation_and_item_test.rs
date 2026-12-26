use dioxus::prelude::*;
use monoxus::{Checkbox, Field};

#[cfg(feature = "native")]
use crate::common;

#[test]
fn field_item_and_validity_vdom_mounts() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Field {
                required: true,
                Field::Label { "Name" }
                Field::Control { placeholder: "Required" }
                Field::Error { r#match: Field::ErrorMatch::ValueMissing, "Please enter your name" }
                Field::Validity {
                    render: move |data: Field::ValidityData| rsx! {
                        span { "{data.value}" }
                    }
                }
                Field::Item {
                    disabled: true,
                    Checkbox { Checkbox::Indicator {} }
                }
            }
        }
    });
    dom.rebuild_in_place();
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};
    use monoxus::{Label, RadioGroup, Switch};

    #[component]
    fn FieldsetInheritanceApp() -> Element {
        let mut disabled = use_signal(|| true);
        rsx! {
            div {
                button {
                    id: "toggle-fs-disabled",
                    onclick: move |_| disabled.set(!disabled()),
                    "Toggle"
                }
                Field::Set {
                    id: "billing-fs",
                    disabled: disabled(),
                    Field::Legend { id: "billing-legend", "Billing details" }
                    Field {
                        id: "company-field",
                        Field::Label { id: "company-label", "Company" }
                        Field::Control { id: "company-input", placeholder: "Enter company" }
                    }
                }
            }
        }
    }

    #[test]
    fn native_fieldset_aria_labelledby_and_disabled_inheritance_no_self_latch() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(FieldsetInheritanceApp);
        advance_frame_and_pump(&mut harness, 0.016);

        {
            let base = harness.base();
            let fs = base.get_node(harness.node("#billing-fs")).unwrap();
            assert_eq!(fs.attr("aria-labelledby".into()), Some("billing-legend"));
            assert!(fs.attr("disabled".into()).is_some());

            let field = base.get_node(harness.node("#company-field")).unwrap();
            assert_eq!(field.attr("data-disabled".into()), Some(""));

            let input = base.get_node(harness.node("#company-input")).unwrap();
            assert!(input.attr("disabled".into()).is_some());
            assert_eq!(input.attr("data-disabled".into()), Some(""));
        }

        // Toggle Field::Set disabled -> false; nested Field must NOT self-latch disabled!
        click_and_pump(&mut harness, "#toggle-fs-disabled");
        {
            let base = harness.base();
            let field = base.get_node(harness.node("#company-field")).unwrap();
            assert_eq!(field.attr("data-disabled".into()), None);
            let input = base.get_node(harness.node("#company-input")).unwrap();
            assert!(input.attr("disabled".into()).is_none());
        }
    }

    #[component]
    fn LeafControlValidationApp() -> Element {
        let mut val = use_signal(String::new);
        rsx! {
            div {
                Field {
                    id: "name-field",
                    required: true,
                    validation_mode: Field::ValidationMode::OnBlur,
                    Field::Label { id: "name-label", "Name" }
                    Field::Control {
                        id: "name-input",
                        placeholder: "Required",
                        value: val(),
                        on_value_change: move |next: String| val.set(next),
                    }
                    Field::Error {
                        id: "name-error",
                        r#match: Field::ErrorMatch::ValueMissing,
                        "Please enter your name"
                    }
                    Field::Description { id: "name-desc", "Visible on your profile" }
                    Field::Validity {
                        render: move |data: Field::ValidityData| {
                            let valid_str = match data.validity.valid {
                                Some(true) => "true",
                                Some(false) => "false",
                                None => "none",
                            };
                            rsx! {
                                span {
                                    id: "validity-probe",
                                    "data-valid-state": valid_str,
                                    "data-missing": if data.validity.value_missing { "true" } else { "false" },
                                }
                            }
                        }
                    }
                }
                button { id: "outside-btn", "Outside" }
            }
        }
    }

    #[test]
    fn native_hybrid_leaf_control_validation_and_validity_part() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(LeafControlValidationApp);
        advance_frame_and_pump(&mut harness, 0.016);

        // Initial neutral state: no error mounted, aria-labelledby links label, aria-describedby has desc only
        assert!(harness.query("#name-error").is_none());
        {
            let base = harness.base();
            let input = base.get_node(harness.node("#name-input")).unwrap();
            assert_eq!(&*input.element_data().unwrap().name.local, "input");
            assert_eq!(input.attr("aria-labelledby".into()), Some("name-label"));
            assert_eq!(input.attr("aria-describedby".into()), Some("name-desc"));
            assert_eq!(input.attr("aria-invalid".into()), None);
            assert_eq!(input.attr("data-touched".into()), None);

            let probe = base.get_node(harness.node("#validity-probe")).unwrap();
            assert_eq!(probe.attr("data-valid-state".into()), Some("none"));
        }

        // Focus + Enter on empty required input triggers touched + valueMissing error
        focus_node(&mut harness, "#name-input");
        {
            let base = harness.base();
            let field = base.get_node(harness.node("#name-field")).unwrap();
            assert_eq!(field.attr("data-focused".into()), Some(""));
        }
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);

        assert!(harness.query("#name-error").is_some());
        {
            let base = harness.base();
            let input = base.get_node(harness.node("#name-input")).unwrap();
            assert_eq!(input.attr("aria-invalid".into()), Some("true"));
            assert_eq!(input.attr("data-invalid".into()), Some(""));
            assert_eq!(input.attr("data-touched".into()), Some(""));
            assert_eq!(
                input.attr("aria-describedby".into()),
                Some("name-desc name-error")
            );

            let probe = base.get_node(harness.node("#validity-probe")).unwrap();
            assert_eq!(probe.attr("data-valid-state".into()), Some("false"));
            assert_eq!(probe.attr("data-missing".into()), Some("true"));
        }
    }

    #[component]
    fn FieldItemNonNativeLabelAndStandaloneLabelApp() -> Element {
        rsx! {
            div {
                Field {
                    id: "item-field",
                    Field::Label { id: "non-native-lbl", native_label: false, "Custom Label" }
                    Field::Item {
                        id: "disabled-item",
                        disabled: true,
                        Checkbox { id: "item-cb", Checkbox::Indicator {} }
                        Switch { id: "item-sw", Switch::Thumb {} }
                        RadioGroup {
                            RadioGroup::Item { id: "item-radio", value: "a" }
                        }
                    }
                }
                Field {
                    id: "standalone-lbl-field",
                    Label { id: "standalone-lbl", "Registered Label" }
                    Field::Control { id: "standalone-lbl-input" }
                }
            }
        }
    }

    #[test]
    fn native_field_item_disabled_non_native_label_and_label_registration() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(FieldItemNonNativeLabelAndStandaloneLabelApp);
        advance_frame_and_pump(&mut harness, 0.016);

        let base = harness.base();
        let nn_lbl = base.get_node(harness.node("#non-native-lbl")).unwrap();
        assert_eq!(nn_lbl.attr("for".into()), None);

        let item = base.get_node(harness.node("#disabled-item")).unwrap();
        assert_eq!(item.attr("data-disabled".into()), Some(""));
        assert_eq!(item.attr("data-monoxus-field-item".into()), Some(""));

        assert_eq!(
            base.get_node(harness.node("#item-cb"))
                .unwrap()
                .attr("data-disabled".into()),
            Some("")
        );
        assert_eq!(
            base.get_node(harness.node("#item-sw"))
                .unwrap()
                .attr("data-disabled".into()),
            Some("")
        );
        assert_eq!(
            base.get_node(harness.node("#item-radio"))
                .unwrap()
                .attr("data-disabled".into()),
            Some("")
        );

        let registered_input = base
            .get_node(harness.node("#standalone-lbl-input"))
            .unwrap();
        assert_eq!(
            registered_input.attr("aria-labelledby".into()),
            Some("standalone-lbl")
        );
    }
}
