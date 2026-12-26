use super::{ComponentCoverageSpec, ExclusionReason, verify_component_coverage};

pub(super) fn verify() {
    // Date Field
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "date-field",
        story_source: include_str!("../../../src/stories/date_field_story.rs"),
        story_parts: &[
            "DateFieldRoot",
            "DateFieldInput",
            "DateFieldSegment",
            "DateFieldLabel",
        ],
        excluded_parts: &[],
        control_props: &[
            ("DateFieldRoot", "disabled", "date-field", "disabled"),
            ("DateFieldRoot", "read_only", "date-field", "read_only"),
            ("DateFieldRoot", "required", "date-field", "required"),
            ("DateFieldRoot", "granularity", "date-field", "granularity"),
            ("DateFieldRoot", "hour_cycle", "date-field", "hour_cycle"),
            (
                "DateFieldRoot",
                "hide_time_zone",
                "date-field",
                "hide_time_zone",
            ),
            ("DateFieldRoot", "locale", "date-field", "locale"),
        ],
        story_props: &[
            ("DateFieldRoot", "default_value"),
            ("DateFieldRoot", "today"),
            ("DateFieldRoot", "min_value"),
            ("DateFieldRoot", "max_value"),
            ("DateFieldInput", "render_children"),
            ("DateFieldSegment", "part"),
            ("DateFieldSegment", "index"),
        ],
        wired_runtime_callbacks: &[
            ("DateFieldRoot", "on_value_change", "date-field"),
            ("DateFieldRoot", "on_invalid", "date-field-validation"),
        ],
        excluded_props: &[
            ("DateFieldRoot", "value", ExclusionReason::InteractiveState),
            (
                "DateFieldRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "DateFieldRoot",
                "placeholder",
                ExclusionReason::InteractiveState,
            ),
            (
                "DateFieldRoot",
                "default_placeholder",
                ExclusionReason::InteractiveState,
            ),
            (
                "DateFieldRoot",
                "on_placeholder_change",
                ExclusionReason::EventCallback,
            ),
            (
                "DateFieldRoot",
                "on_placeholder_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "DateFieldRoot",
                "on_focus_out",
                ExclusionReason::EventCallback,
            ),
            (
                "DateFieldRoot",
                "read_only_segments",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "DateFieldRoot",
                "is_date_unavailable",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "DateFieldRoot",
                "validate",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "DateFieldRoot",
                "error_message_id",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            ("DateFieldRoot", "dir", ExclusionReason::GlobalPresentation),
            ("DateFieldInput", "name", ExclusionReason::FormPlumbing),
            ("DateFieldInput", "form", ExclusionReason::FormPlumbing),
            (
                "DateFieldInput",
                "on_focus_out",
                ExclusionReason::EventCallback,
            ),
            (
                "DateFieldSegment",
                "on_paste",
                ExclusionReason::EventCallback,
            ),
        ],
    });

    // Time Field
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "time-field",
        story_source: include_str!("../../../src/stories/time_field_story.rs"),
        story_parts: &[
            "TimeFieldRoot",
            "TimeFieldInput",
            "TimeFieldSegment",
            "TimeFieldLabel",
        ],
        excluded_parts: &[],
        control_props: &[
            ("TimeFieldRoot", "disabled", "time-field", "disabled"),
            ("TimeFieldRoot", "read_only", "time-field", "read_only"),
            ("TimeFieldRoot", "required", "time-field", "required"),
            ("TimeFieldRoot", "granularity", "time-field", "granularity"),
            ("TimeFieldRoot", "hour_cycle", "time-field", "hour_cycle"),
            ("TimeFieldRoot", "locale", "time-field", "locale"),
        ],
        story_props: &[
            ("TimeFieldRoot", "default_value"),
            ("TimeFieldRoot", "min_value"),
            ("TimeFieldRoot", "max_value"),
            ("TimeFieldInput", "render_children"),
            ("TimeFieldSegment", "part"),
            ("TimeFieldSegment", "index"),
        ],
        wired_runtime_callbacks: &[
            ("TimeFieldRoot", "on_value_change", "time-field"),
            ("TimeFieldRoot", "on_invalid", "time-field-validation"),
        ],
        excluded_props: &[
            ("TimeFieldRoot", "value", ExclusionReason::InteractiveState),
            (
                "TimeFieldRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeFieldRoot",
                "placeholder",
                ExclusionReason::InteractiveState,
            ),
            (
                "TimeFieldRoot",
                "default_placeholder",
                ExclusionReason::InteractiveState,
            ),
            (
                "TimeFieldRoot",
                "on_placeholder_change",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeFieldRoot",
                "on_placeholder_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeFieldRoot",
                "on_focus_out",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeFieldRoot",
                "read_only_segments",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "TimeFieldRoot",
                "validate",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "TimeFieldRoot",
                "error_message_id",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            ("TimeFieldRoot", "dir", ExclusionReason::GlobalPresentation),
            ("TimeFieldInput", "name", ExclusionReason::FormPlumbing),
            ("TimeFieldInput", "form", ExclusionReason::FormPlumbing),
            (
                "TimeFieldInput",
                "on_focus_out",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeFieldSegment",
                "on_paste",
                ExclusionReason::EventCallback,
            ),
        ],
    });

    // Date Range Field
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "date-range-field",
        story_source: include_str!("../../../src/stories/date_range_field_story.rs"),
        story_parts: &[
            "DateRangeFieldRoot",
            "DateRangeFieldInput",
            "DateFieldSegment",
            "DateRangeFieldLabel",
        ],
        excluded_parts: &[],
        control_props: &[
            (
                "DateRangeFieldRoot",
                "disabled",
                "date-range-field",
                "disabled",
            ),
            (
                "DateRangeFieldRoot",
                "read_only",
                "date-range-field",
                "read_only",
            ),
            (
                "DateRangeFieldRoot",
                "required",
                "date-range-field",
                "required",
            ),
            (
                "DateRangeFieldRoot",
                "granularity",
                "date-range-field",
                "granularity",
            ),
            (
                "DateRangeFieldRoot",
                "hour_cycle",
                "date-range-field",
                "hour_cycle",
            ),
            (
                "DateRangeFieldRoot",
                "hide_time_zone",
                "date-range-field",
                "hide_time_zone",
            ),
            ("DateRangeFieldRoot", "locale", "date-range-field", "locale"),
        ],
        story_props: &[
            ("DateRangeFieldRoot", "default_value"),
            ("DateRangeFieldRoot", "today"),
            ("DateRangeFieldInput", "kind"),
            ("DateRangeFieldInput", "render_children"),
            ("DateFieldSegment", "part"),
            ("DateFieldSegment", "index"),
        ],
        wired_runtime_callbacks: &[(
            "DateRangeFieldRoot",
            "on_value_change",
            "date-range-field",
        )],
        excluded_props: &[
            (
                "DateRangeFieldRoot",
                "value",
                ExclusionReason::InteractiveState,
            ),
            (
                "DateRangeFieldRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "DateRangeFieldRoot",
                "start_value",
                ExclusionReason::InteractiveState,
            ),
            (
                "DateRangeFieldRoot",
                "on_start_value_change",
                ExclusionReason::EventCallback,
            ),
            (
                "DateRangeFieldRoot",
                "on_start_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "DateRangeFieldRoot",
                "end_value",
                ExclusionReason::InteractiveState,
            ),
            (
                "DateRangeFieldRoot",
                "on_end_value_change",
                ExclusionReason::EventCallback,
            ),
            (
                "DateRangeFieldRoot",
                "on_end_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "DateRangeFieldRoot",
                "placeholder",
                ExclusionReason::InteractiveState,
            ),
            (
                "DateRangeFieldRoot",
                "default_placeholder",
                ExclusionReason::InteractiveState,
            ),
            (
                "DateRangeFieldRoot",
                "on_placeholder_change",
                ExclusionReason::EventCallback,
            ),
            (
                "DateRangeFieldRoot",
                "on_placeholder_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "DateRangeFieldRoot",
                "on_focus_out",
                ExclusionReason::EventCallback,
            ),
            (
                "DateRangeFieldRoot",
                "min_value",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "DateRangeFieldRoot",
                "max_value",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "DateRangeFieldRoot",
                "read_only_segments",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "DateRangeFieldRoot",
                "is_date_unavailable",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "DateRangeFieldRoot",
                "validate",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "DateRangeFieldRoot",
                "on_invalid",
                ExclusionReason::EventCallback,
            ),
            (
                "DateRangeFieldRoot",
                "error_message_id",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "DateRangeFieldRoot",
                "dir",
                ExclusionReason::GlobalPresentation,
            ),
            ("DateRangeFieldInput", "name", ExclusionReason::FormPlumbing),
            ("DateRangeFieldInput", "form", ExclusionReason::FormPlumbing),
            (
                "DateFieldSegment",
                "on_paste",
                ExclusionReason::EventCallback,
            ),
        ],
    });

    // Time Range Field
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "time-range-field",
        story_source: include_str!("../../../src/stories/time_range_field_story.rs"),
        story_parts: &[
            "TimeRangeFieldRoot",
            "TimeRangeFieldInput",
            "TimeFieldSegment",
            "TimeRangeFieldLabel",
        ],
        excluded_parts: &[],
        control_props: &[
            (
                "TimeRangeFieldRoot",
                "disabled",
                "time-range-field",
                "disabled",
            ),
            (
                "TimeRangeFieldRoot",
                "read_only",
                "time-range-field",
                "read_only",
            ),
            (
                "TimeRangeFieldRoot",
                "required",
                "time-range-field",
                "required",
            ),
            (
                "TimeRangeFieldRoot",
                "granularity",
                "time-range-field",
                "granularity",
            ),
            (
                "TimeRangeFieldRoot",
                "hour_cycle",
                "time-range-field",
                "hour_cycle",
            ),
            ("TimeRangeFieldRoot", "locale", "time-range-field", "locale"),
        ],
        story_props: &[
            ("TimeRangeFieldRoot", "default_value"),
            ("TimeRangeFieldInput", "kind"),
            ("TimeRangeFieldInput", "render_children"),
            ("TimeFieldSegment", "part"),
            ("TimeFieldSegment", "index"),
        ],
        wired_runtime_callbacks: &[(
            "TimeRangeFieldRoot",
            "on_value_change",
            "time-range-field",
        )],
        excluded_props: &[
            (
                "TimeRangeFieldRoot",
                "value",
                ExclusionReason::InteractiveState,
            ),
            (
                "TimeRangeFieldRoot",
                "default_placeholder",
                ExclusionReason::InteractiveState,
            ),
            (
                "TimeRangeFieldRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeRangeFieldRoot",
                "start_value",
                ExclusionReason::InteractiveState,
            ),
            (
                "TimeRangeFieldRoot",
                "on_start_value_change",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeRangeFieldRoot",
                "on_start_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeRangeFieldRoot",
                "end_value",
                ExclusionReason::InteractiveState,
            ),
            (
                "TimeRangeFieldRoot",
                "on_end_value_change",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeRangeFieldRoot",
                "on_end_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeRangeFieldRoot",
                "placeholder",
                ExclusionReason::InteractiveState,
            ),
            (
                "TimeRangeFieldRoot",
                "on_placeholder_change",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeRangeFieldRoot",
                "on_placeholder_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeRangeFieldRoot",
                "on_focus_out",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeRangeFieldRoot",
                "min_value",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "TimeRangeFieldRoot",
                "max_value",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "TimeRangeFieldRoot",
                "read_only_segments",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "TimeRangeFieldRoot",
                "validate",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "TimeRangeFieldRoot",
                "on_invalid",
                ExclusionReason::EventCallback,
            ),
            (
                "TimeRangeFieldRoot",
                "error_message_id",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "TimeRangeFieldRoot",
                "dir",
                ExclusionReason::GlobalPresentation,
            ),
            ("TimeRangeFieldInput", "name", ExclusionReason::FormPlumbing),
            ("TimeRangeFieldInput", "form", ExclusionReason::FormPlumbing),
            (
                "TimeFieldSegment",
                "on_paste",
                ExclusionReason::EventCallback,
            ),
        ],
    });
}
