use monoxus::OtpField;

const OTP_LENGTH: usize = 6;

rsx! {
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
}