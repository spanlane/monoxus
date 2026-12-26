use dioxus::prelude::*;
use monoxus::OtpField;

#[component]
fn OtpFieldBaseUiGroupedScenario() -> Element {
    rsx! {
        OtpField {
            id: "otp-baseui-root",
            length: 4,
            default_value: "AB",
            validation_type: OtpField::ValidationType::Alphanumeric,
            required: true,
            read_only: false,
            OtpField::Input { id: "otp-slot-0", index: 0 }
            OtpField::Input { id: "otp-slot-1", index: 1 }
            OtpField::Separator { id: "otp-sep", "-" }
            OtpField::Separator { id: "otp-sep-dec", decorative: true, "/" }
            OtpField::Input { id: "otp-slot-2", index: 2 }
            OtpField::Input { id: "otp-slot-3", index: 3 }
        }
    }
}

#[component]
fn OtpFieldCompleteAndReadOnlyScenario() -> Element {
    rsx! {
        OtpField {
            id: "otp-complete-root",
            length: 4,
            default_value: "1234",
            read_only: true,
            OtpField::Input { id: "otp-c-0", index: 0 }
            OtpField::Input { id: "otp-c-1", index: 1 }
            OtpField::Input { id: "otp-c-2", index: 2 }
            OtpField::Input { id: "otp-c-3", index: 3 }
        }
    }
}

#[test]
fn otp_field_base_ui_input_and_separator_mount_in_vdom() {
    let mut dom = VirtualDom::new(OtpFieldBaseUiGroupedScenario);
    dom.rebuild_in_place();

    let mut complete = VirtualDom::new(OtpFieldCompleteAndReadOnlyScenario);
    complete.rebuild_in_place();
}

#[cfg(feature = "native")]
#[test]
fn native_otp_field_input_projects_chars_and_emits_base_ui_state_attrs() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(OtpFieldBaseUiGroupedScenario);

    assert!(harness.attr("#otp-baseui-root", "data-filled").is_some());
    assert!(harness.attr("#otp-baseui-root", "data-required").is_some());
    assert!(harness.attr("#otp-baseui-root", "data-complete").is_none());
    assert!(harness.attr("#otp-baseui-root", "data-readonly").is_none());

    assert_eq!(harness.text_content("#otp-slot-0"), "A");
    assert_eq!(harness.text_content("#otp-slot-1"), "B");
    assert_eq!(harness.text_content("#otp-slot-2"), "");
    assert!(harness.attr("#otp-slot-0", "data-filled").is_some());
    assert!(harness.attr("#otp-slot-2", "data-filled").is_none());

    assert_eq!(
        harness.attr("#otp-sep", "role").as_deref(),
        Some("separator")
    );
    assert_eq!(
        harness.attr("#otp-sep-dec", "role").as_deref(),
        Some("none")
    );
    assert_eq!(harness.text_content("#otp-sep"), "-");
    assert!(
        harness
            .attr("#otp-sep", "data-monoxus-otp-field-separator")
            .is_some()
    );
}

#[cfg(feature = "native")]
#[test]
fn native_otp_field_complete_and_readonly_attrs_propagate_to_root_and_slots() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(OtpFieldCompleteAndReadOnlyScenario);

    assert!(harness.attr("#otp-complete-root", "data-complete").is_some());
    assert!(harness.attr("#otp-complete-root", "data-filled").is_some());
    assert!(harness.attr("#otp-complete-root", "data-readonly").is_some());
    assert!(harness.attr("#otp-c-0", "data-complete").is_some());
    assert!(harness.attr("#otp-c-0", "data-readonly").is_some());
    assert!(harness.attr("#otp-c-0", "data-filled").is_some());
    assert_eq!(harness.text_content("#otp-c-3"), "4");
}

#[cfg(feature = "native")]
#[test]
fn native_otp_field_default_numeric_vs_explicit_pattern_any() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    #[component]
    fn OtpFieldPatternPrecedenceScenario() -> Element {
        rsx! {
            div {
                OtpField {
                    id: "otp-default-numeric-root",
                    length: 4,
                    default_value: "a1b2",
                    OtpField::Input { id: "otp-num-0", index: 0 }
                    OtpField::Input { id: "otp-num-1", index: 1 }
                    OtpField::Input { id: "otp-num-2", index: 2 }
                    OtpField::Input { id: "otp-num-3", index: 3 }
                }
                OtpField {
                    id: "otp-explicit-any-root",
                    length: 4,
                    pattern: OtpField::Pattern::Any,
                    default_value: "a1b2",
                    OtpField::Input { id: "otp-any-0", index: 0 }
                    OtpField::Input { id: "otp-any-1", index: 1 }
                    OtpField::Input { id: "otp-any-2", index: 2 }
                    OtpField::Input { id: "otp-any-3", index: 3 }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(OtpFieldPatternPrecedenceScenario);

    // Default omitted pattern & validation_type resolves to Numeric (Digits): rejects "a", "b"
    assert_eq!(harness.text_content("#otp-num-0"), "1");
    assert_eq!(harness.text_content("#otp-num-1"), "2");
    assert_eq!(harness.text_content("#otp-num-2"), "");

    // Explicit OtpField::Pattern::Any preserves non-digit chars ("a", "b")
    assert_eq!(harness.text_content("#otp-any-0"), "a");
    assert_eq!(harness.text_content("#otp-any-1"), "1");
    assert_eq!(harness.text_content("#otp-any-2"), "b");
    assert_eq!(harness.text_content("#otp-any-3"), "2");
}
