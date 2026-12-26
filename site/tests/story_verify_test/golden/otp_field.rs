use dioxus::prelude::*;
use monoxus::OtpField;
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn otp_field_codegen_matches_rustc_compiled_golden() {
    const OTP_LENGTH: usize = 6;

    // 1. otp-field (Default)
    let default_otp = golden! {
        div {
            label {
                r#for: "otp-hero",
                "Verification code"
            }
            OtpField {
                input_id: "otp-hero",
                length: OTP_LENGTH,
                aria_describedby: "otp-hero-desc",
                for index in 0..OTP_LENGTH {
                    OtpField::Input {
                        index: index,
                    }
                }
            }
            p {
                id: "otp-hero-desc",
                "Enter the 6-digit code we sent to your device."
            }
        }
    };
    let generated_default = render_code_with_controls("otp-field", &[], false);
    assert!(generated_default.contains("use monoxus::OtpField;"));
    assert!(preamble_of(&generated_default).contains(&squash("const OTP_LENGTH: usize = 6;")));
    assert_eq!(body_of(&generated_default), squash(default_otp));

    // 2. otp-field-alphanumeric
    let alpha_otp = golden! {
        div {
            label {
                r#for: "otp-alphanumeric",
                "Recovery code"
            }
            OtpField {
                input_id: "otp-alphanumeric",
                length: OTP_LENGTH,
                validation_type: OtpField::ValidationType::Alphanumeric,
                aria_describedby: "otp-alphanumeric-desc",
                for index in 0..OTP_LENGTH {
                    OtpField::Input {
                        index: index,
                    }
                }
            }
            p {
                id: "otp-alphanumeric-desc",
                "Enter the 6-character recovery code, such as "
                code {
                    "A7C9XZ"
                }
                "."
            }
        }
    };
    let generated_alpha = render_code_with_controls("otp-field-alphanumeric", &[], false);
    assert_eq!(body_of(&generated_alpha), squash(alpha_otp));

    // 3. otp-field-grouped
    let grouped_otp = golden! {
        div {
            label {
                r#for: "otp-grouped",
                "Verification code"
            }
            OtpField {
                input_id: "otp-grouped",
                length: OTP_LENGTH,
                aria_describedby: "otp-grouped-desc",
                div {
                    for index in 0..3 {
                        OtpField::Input {
                            index: index,
                        }
                    }
                }
                OtpField::Separator {}
                div {
                    for index in 3..OTP_LENGTH {
                        OtpField::Input {
                            index: index,
                        }
                    }
                }
            }
            p {
                id: "otp-grouped-desc",
                "Enter the 6-digit code split into two 3-digit groups."
            }
        }
    };
    let generated_grouped = render_code_with_controls("otp-field-grouped", &[], false);
    assert_eq!(body_of(&generated_grouped), squash(grouped_otp));

    // 4. otp-field-custom-sanitize
    let sanitize_otp = golden! {
        div {
            label {
                r#for: "otp-custom-sanitize",
                "Invite code"
            }
            OtpField {
                input_id: "otp-custom-sanitize",
                length: OTP_LENGTH,
                validation_type: OtpField::ValidationType::Alphanumeric,
                normalize_value: |value: String| value.to_uppercase(),
                aria_describedby: "otp-custom-sanitize-desc",
                for index in 0..OTP_LENGTH {
                    OtpField::Input {
                        index: index,
                    }
                }
            }
            p {
                id: "otp-custom-sanitize-desc",
                "Letters are automatically converted to uppercase."
            }
        }
    };
    let generated_sanitize = render_code_with_controls("otp-field-custom-sanitize", &[], false);
    assert_eq!(body_of(&generated_sanitize), squash(sanitize_otp));

    // 5. otp-field-password
    let password_otp = golden! {
        div {
            label {
                r#for: "otp-password",
                "Access code"
            }
            OtpField {
                input_id: "otp-password",
                length: OTP_LENGTH,
                mask: true,
                aria_describedby: "otp-password-desc",
                for index in 0..OTP_LENGTH {
                    OtpField::Input {
                        index: index,
                    }
                }
            }
            p {
                id: "otp-password-desc",
                "Use mask to obscure the code on shared screens."
            }
        }
    };
    let generated_password = render_code_with_controls("otp-field-password", &[], false);
    assert_eq!(body_of(&generated_password), squash(password_otp));

    // Control toggle check on otp-field-password
    let unmasked_otp = golden! {
        div {
            label {
                r#for: "otp-password",
                "Access code"
            }
            OtpField {
                input_id: "otp-password",
                length: OTP_LENGTH,
                aria_describedby: "otp-password-desc",
                for index in 0..OTP_LENGTH {
                    OtpField::Input {
                        index: index,
                    }
                }
            }
            p {
                id: "otp-password-desc",
                "Use mask to obscure the code on shared screens."
            }
        }
    };
    let generated_unmasked = render_code_with_controls(
        "otp-field-password",
        &[("mask", ControlValue::Boolean(false))],
        false,
    );
    assert_eq!(body_of(&generated_unmasked), squash(unmasked_otp));
}
