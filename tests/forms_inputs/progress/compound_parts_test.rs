use dioxus::prelude::*;
use monoxus::Progress;

#[component]
fn ProgressCompoundScenario() -> Element {
    rsx! {
        Progress {
            id: "prog-compound",
            value: 40.0,
            max: 100.0,
            Progress::Label { id: "prog-compound-label", "Export data" }
            Progress::Value { id: "prog-compound-value" }
            Progress::Track {
                id: "prog-compound-track",
                Progress::Indicator { id: "prog-compound-indicator" }
            }
        }
    }
}

#[component]
fn ProgressIndeterminateAndTransformScenario() -> Element {
    rsx! {
        div {
            Progress {
                id: "prog-indet",
                Progress::Value { id: "prog-indet-value" }
                Progress::Track {
                    id: "prog-indet-track",
                    Progress::Indicator { id: "prog-indet-indicator" }
                }
            }
            Progress {
                id: "prog-complete",
                value: 100.0,
                Progress::Indicator {
                    id: "prog-complete-indicator",
                    style: "transform: translateX(0%);",
                }
            }
        }
    }
}

#[test]
fn progress_compound_parts_mount_in_vdom() {
    let mut dom = VirtualDom::new(ProgressCompoundScenario);
    dom.rebuild_in_place();

    let mut indet = VirtualDom::new(ProgressIndeterminateAndTransformScenario);
    indet.rebuild_in_place();
}

#[cfg(feature = "native")]
#[test]
fn native_progress_compound_parts_emit_state_attrs_and_indicator_style() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(ProgressCompoundScenario);

    assert_eq!(
        harness.attr("#prog-compound", "aria-labelledby").as_deref(),
        Some("prog-compound-label")
    );
    assert!(harness.attr("#prog-compound", "data-progressing").is_some());
    assert!(harness.attr("#prog-compound", "data-complete").is_none());
    assert!(harness.attr("#prog-compound", "data-indeterminate").is_none());
    assert_eq!(harness.text_content("#prog-compound-value"), "40%");
    assert_eq!(
        harness.attr("#prog-compound-value", "aria-hidden").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#prog-compound-indicator", "style").as_deref(),
        Some("inset-inline-start: 0; height: inherit; width: 40%;")
    );
    assert!(harness.attr("#prog-compound-track", "data-progress-track").is_some());
}

#[cfg(feature = "native")]
#[test]
fn native_progress_indeterminate_omits_width_and_transform_compat_preserved() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(ProgressIndeterminateAndTransformScenario);

    assert!(harness.attr("#prog-indet", "data-indeterminate").is_some());
    assert!(harness.attr("#prog-indet-indicator", "style").is_none());
    assert_eq!(harness.text_content("#prog-indet-value"), "");

    assert!(harness.attr("#prog-complete", "data-complete").is_some());
    let complete_style = harness
        .attr("#prog-complete-indicator", "style")
        .unwrap_or_default();
    assert!(complete_style.contains("transform: translateX(0%);"));
    assert!(!complete_style.contains("width:"));
}
