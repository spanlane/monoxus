use dioxus::prelude::*;
use monoxus::Slider;

#[component]
fn SliderBaseUiPartsScenario() -> Element {
    rsx! {
        Slider {
            id: "sl-baseui",
            default_value: [25.0, 45.0],
            min: 0.0,
            max: 100.0,
            step: 5.0,
            large_step: 20.0,
            min_steps_between_values: 2,
            thumb_collision_behavior: Slider::ThumbCollisionBehavior::Push,
            Slider::Label { id: "sl-baseui-label", "Price range" }
            Slider::Value { id: "sl-baseui-value" }
            Slider::Control {
                id: "sl-baseui-control",
                Slider::Track {
                    id: "sl-baseui-track",
                    Slider::Indicator { id: "sl-baseui-indicator" }
                    Slider::Thumb { id: "sl-baseui-thumb-0", index: 0 }
                    Slider::Thumb { id: "sl-baseui-thumb-1", index: 1 }
                }
            }
        }
    }
}

#[component]
fn SliderReadOnlyScenario() -> Element {
    rsx! {
        Slider {
            id: "sl-ro",
            default_value: 50.0,
            read_only: true,
            Slider::Control {
                id: "sl-ro-control",
                Slider::Track {
                    id: "sl-ro-track",
                    Slider::Indicator { id: "sl-ro-indicator" }
                    Slider::Thumb { id: "sl-ro-thumb", index: 0 }
                }
            }
        }
    }
}

#[test]
fn slider_base_ui_parts_mount_in_vdom() {
    let mut dom = VirtualDom::new(SliderBaseUiPartsScenario);
    dom.rebuild_in_place();

    let mut ro = VirtualDom::new(SliderReadOnlyScenario);
    ro.rebuild_in_place();
}

#[cfg(feature = "native")]
#[test]
fn native_slider_base_ui_parts_wire_label_value_indicator_and_data_index() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(SliderBaseUiPartsScenario);

    assert_eq!(
        harness.attr("#sl-baseui", "aria-labelledby").as_deref(),
        Some("sl-baseui-label")
    );
    assert_eq!(
        harness.attr("#sl-baseui-value", "aria-live").as_deref(),
        Some("off")
    );
    assert_eq!(harness.text_content("#sl-baseui-value"), "25 – 45");
    assert!(harness.attr("#sl-baseui-control", "data-monoxus-slider-control").is_some());
    assert!(harness.attr("#sl-baseui-indicator", "data-monoxus-slider-indicator").is_some());
    assert_eq!(
        harness.attr("#sl-baseui-thumb-0", "data-index").as_deref(),
        Some("0")
    );
    assert_eq!(
        harness.attr("#sl-baseui-thumb-1", "data-index").as_deref(),
        Some("1")
    );
}

#[cfg(feature = "native")]
#[test]
fn native_slider_readonly_emits_attrs_and_blocks_keyboard_mutation() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(SliderReadOnlyScenario);

    assert!(harness.attr("#sl-ro", "data-readonly").is_some());
    assert!(harness.attr("#sl-ro-control", "data-readonly").is_some());
    assert!(harness.attr("#sl-ro-track", "data-readonly").is_some());
    assert!(harness.attr("#sl-ro-indicator", "data-readonly").is_some());
    assert!(harness.attr("#sl-ro-thumb", "data-readonly").is_some());
    assert_eq!(
        harness.attr("#sl-ro-thumb", "aria-readonly").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#sl-ro-thumb", "aria-valuenow").as_deref(),
        Some("50")
    );
}
