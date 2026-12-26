use super::{ComponentCoverageSpec, ExclusionReason, verify_component_coverage};

pub(super) fn verify() {
    // Field
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "field",
        story_source: include_str!("../../../src/stories/field_story.rs"),
        story_parts: &[
            "FieldRoot",
            "FieldSet",
            "FieldLegend",
            "FieldLabel",
            "FieldControl",
            "FieldDescription",
            "FieldError",
        ],
        excluded_parts: &[
            ("FieldItem", ExclusionReason::PartLevelOverride),
            ("FieldValidity", ExclusionReason::PartLevelOverride),
        ],
        control_props: &[
            ("FieldRoot", "invalid", "field", "invalid"),
            ("FieldRoot", "disabled", "field", "disabled"),
            ("FieldRoot", "required", "field", "required"),
            ("FieldRoot", "read_only", "field", "read_only"),
            ("FieldRoot", "orientation", "field", "orientation"),
            ("FieldRoot", "validation_mode", "field", "validation_mode"),
            ("FieldSet", "disabled", "field-fieldset", "disabled"),
            ("FieldSet", "invalid", "field-fieldset", "invalid"),
            ("FieldLegend", "variant", "field-fieldset", "legend_variant"),
        ],
        story_props: &[
            ("FieldRoot", "name"),
            ("FieldError", "r#match"),
        ],
        wired_runtime_callbacks: &[("FieldControl", "on_value_change", "field")],
        excluded_props: &[
            ("FieldRoot", "touched", ExclusionReason::InteractiveState),
            ("FieldRoot", "dirty", ExclusionReason::InteractiveState),
            ("FieldSet", "name", ExclusionReason::FormPlumbing),
            ("FieldSet", "required", ExclusionReason::FormPlumbing),
            ("FieldSet", "read_only", ExclusionReason::FormPlumbing),
            ("FieldSet", "orientation", ExclusionReason::PartLevelOverride),
            ("FieldLabel", "r#for", ExclusionReason::DomOrPortalPlumbing),
            (
                "FieldLabel",
                "native_label",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            ("FieldLabel", "on_mouse_down", ExclusionReason::EventCallback),
            ("FieldControl", "name", ExclusionReason::FormPlumbing),
            (
                "FieldControl",
                "disabled",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "FieldControl",
                "read_only",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "FieldControl",
                "required",
                ExclusionReason::PartLevelOverride,
            ),
            ("FieldControl", "value", ExclusionReason::InteractiveState),
            (
                "FieldControl",
                "default_value",
                ExclusionReason::InteractiveState,
            ),
            ("FieldControl", "child", ExclusionReason::DomOrPortalPlumbing),
            ("FieldError", "errors", ExclusionReason::InteractiveState),
            (
                "FieldError",
                "force_mount",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "FieldError",
                "live_mode",
                ExclusionReason::ScreenReaderOnly,
            ),
            ("FieldError", "child", ExclusionReason::DomOrPortalPlumbing),
        ],
    });

    // Label
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "label",
        story_source: include_str!("../../../src/stories/label_story.rs"),
        story_parts: &["Label"],
        excluded_parts: &[],
        control_props: &[
            ("Label", "disabled", "label", "disabled"),
            ("Label", "invalid", "label", "invalid"),
            ("Label", "required", "label", "required"),
        ],
        story_props: &[("Label", "r#for")],
        wired_runtime_callbacks: &[("Label", "on_mouse_down", "label")],
        excluded_props: &[],
    });
}
