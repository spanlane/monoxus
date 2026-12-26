use dioxus::prelude::*;
use monoxus::{Field, Label};
use storybooxus::storycore::ControlValue;

use super::{body_of, render_code_with_controls, squash};

#[test]
fn field_and_label_codegen_match_rustc_compiled_golden() {
    let default_field = golden! {
        Field {
            name: "name",
            required: true,
            validation_mode: Field::ValidationMode::OnBlur,
            Field::Label {
                "Name"
            }
            Field::Control {
                placeholder: "Required",
            }
            Field::Error {
                r#match: Field::ErrorMatch::ValueMissing,
                "Please enter your name"
            }
            Field::Description {
                "Visible on your profile"
            }
        }
    };
    let generated_field = render_code_with_controls("field", &[], false);
    assert!(generated_field.contains("use monoxus::Field;"));
    assert_eq!(body_of(&generated_field), squash(default_field));

    let default_fieldset = golden! {
        Field::Set {
            Field::Legend {
                "Billing details"
            }
            Field {
                name: "company",
                Field::Label {
                    "Company"
                }
                Field::Control {
                    placeholder: "Enter company name",
                }
            }
            Field {
                name: "tax-id",
                Field::Label {
                    "Tax ID"
                }
                Field::Control {
                    placeholder: "Enter fiscal number",
                }
            }
        }
    };
    let generated_fieldset = render_code_with_controls("field-fieldset", &[], false);
    assert!(generated_fieldset.contains("use monoxus::Field;"));
    assert_eq!(body_of(&generated_fieldset), squash(default_fieldset));

    let default_label = golden! {
        div {
            Label {
                r#for: "label-demo-input",
                "First name"
            }
            input {
                id: "label-demo-input",
                r#type: "text",
                initial_value: "Alex Morgan",
                placeholder: "Enter first name",
            }
        }
    };
    let generated_label = render_code_with_controls("label", &[], false);
    assert!(generated_label.contains("use monoxus::Label;"));
    assert_eq!(body_of(&generated_label), squash(default_label));

    let custom_label = golden! {
        div {
            Label {
                r#for: "label-demo-input",
                disabled: true,
                invalid: true,
                required: true,
                "Email"
            }
            input {
                id: "label-demo-input",
                r#type: "text",
                initial_value: "Alex Morgan",
                placeholder: "Enter first name",
            }
        }
    };
    let generated_custom_label = render_code_with_controls(
        "label",
        &[
            ("label", ControlValue::Text("Email".into())),
            ("disabled", ControlValue::Boolean(true)),
            ("invalid", ControlValue::Boolean(true)),
            ("required", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert_eq!(body_of(&generated_custom_label), squash(custom_label));
}
