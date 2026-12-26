use dioxus::prelude::*;
use monoxus::Meter;

#[component]
fn MeterCompoundScenario() -> Element {
    rsx! {
        Meter {
            id: "meter-compound",
            min: 0.0,
            max: 100.0,
            value: 24.0,
            Meter::Label { id: "meter-compound-label", "Storage Used" }
            Meter::Value { id: "meter-compound-value" }
            Meter::Track {
                id: "meter-compound-track",
                Meter::Indicator { id: "meter-compound-indicator" }
            }
        }
    }
}

#[component]
fn MeterCustomRenderAndOverrideScenario() -> Element {
    rsx! {
        Meter {
            id: "meter-override",
            min: 0.0,
            max: 200.0,
            value: 50.0,
            get_aria_value_text: Callback::new(|(formatted, raw): (String, f64)| {
                format!("{raw} GB ({formatted})")
            }),
            Meter::Label { id: "meter-override-label", "Disk" }
            Meter::Value {
                id: "meter-override-value",
                render: Callback::new(|(formatted, raw): (String, f64)| {
                    rsx! { "{formatted} [{raw}]" }
                }),
            }
            Meter::Track {
                id: "meter-override-track",
                Meter::Indicator {
                    id: "meter-override-indicator",
                    style: "transform: scaleX(0.25);",
                }
            }
        }
    }
}

#[test]
fn meter_compound_parts_mount_in_vdom() {
    let mut dom = VirtualDom::new(MeterCompoundScenario);
    dom.rebuild_in_place();

    let mut custom = VirtualDom::new(MeterCustomRenderAndOverrideScenario);
    custom.rebuild_in_place();
}

#[cfg(feature = "native")]
#[test]
fn native_meter_compound_parts_wire_aria_and_indicator_style() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(MeterCompoundScenario);

    assert_eq!(
        harness.attr("#meter-compound", "role").as_deref(),
        Some("meter")
    );
    assert_eq!(
        harness.attr("#meter-compound", "aria-labelledby").as_deref(),
        Some("meter-compound-label")
    );
    assert_eq!(
        harness.attr("#meter-compound", "aria-valuetext").as_deref(),
        Some("24%")
    );
    assert_eq!(
        harness.attr("#meter-compound-value", "aria-hidden").as_deref(),
        Some("true")
    );
    assert_eq!(harness.text_content("#meter-compound-value"), "24%");
    assert_eq!(
        harness.attr("#meter-compound-indicator", "style").as_deref(),
        Some("inset-inline-start: 0; height: inherit; width: 24%;")
    );
    assert!(harness.attr("#meter-compound-track", "data-meter-track").is_some());
    assert!(harness.attr("#meter-compound-label", "data-meter-label").is_some());
}

#[cfg(feature = "native")]
#[test]
fn native_meter_custom_value_text_and_indicator_transform_override() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(MeterCustomRenderAndOverrideScenario);

    assert_eq!(
        harness.attr("#meter-override", "aria-valuetext").as_deref(),
        Some("50 GB (25%)")
    );
    assert_eq!(harness.text_content("#meter-override-value"), "25% [50]");
    let ind_style = harness
        .attr("#meter-override-indicator", "style")
        .unwrap_or_default();
    assert!(
        ind_style.contains("transform: scaleX(0.25);"),
        "expected consumer transform style, got {ind_style:?}"
    );
    assert!(
        !ind_style.contains("width:"),
        "expected default width omitted when consumer sets transform, got {ind_style:?}"
    );
}
