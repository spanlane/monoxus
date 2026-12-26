use super::{ComponentCoverageSpec, ExclusionReason, verify_component_coverage};

pub(super) fn verify() {
    // OTP Field
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "otp-field",
        story_source: include_str!("../../../src/stories/otp_field_story.rs"),
        story_parts: &["OtpFieldRoot", "OtpFieldInput", "OtpFieldSeparator"],
        excluded_parts: &[],
        control_props: &[
            ("OtpFieldRoot", "disabled", "otp-field", "disabled"),
            ("OtpFieldRoot", "read_only", "otp-field", "read_only"),
            ("OtpFieldRoot", "required", "otp-field", "required"),
            ("OtpFieldRoot", "invalid", "otp-field", "invalid"),
            ("OtpFieldRoot", "mask", "otp-field-password", "mask"),
        ],
        story_props: &[
            ("OtpFieldRoot", "input_id"),
            ("OtpFieldRoot", "length"),
            ("OtpFieldRoot", "validation_type"),
            ("OtpFieldRoot", "normalize_value"),
            ("OtpFieldInput", "index"),
        ],
        wired_runtime_callbacks: &[
            ("OtpFieldRoot", "on_value_change", "otp-field"),
            ("OtpFieldRoot", "on_value_complete", "otp-field"),
            ("OtpFieldRoot", "on_value_invalid", "otp-field-custom-sanitize"),
        ],
        excluded_props: &[
            ("OtpFieldRoot", "value", ExclusionReason::InteractiveState),
            (
                "OtpFieldRoot",
                "default_value",
                ExclusionReason::InteractiveState,
            ),
            (
                "OtpFieldRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            ("OtpFieldRoot", "on_complete", ExclusionReason::CompatAlias),
            (
                "OtpFieldRoot",
                "paste_transformer",
                ExclusionReason::EventCallback,
            ),
            ("OtpFieldRoot", "max_length", ExclusionReason::CompatAlias),
            ("OtpFieldRoot", "pattern", ExclusionReason::CompatAlias),
            (
                "OtpFieldRoot",
                "text_align",
                ExclusionReason::GlobalPresentation,
            ),
            (
                "OtpFieldRoot",
                "input_mode",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "OtpFieldRoot",
                "autocomplete",
                ExclusionReason::FormPlumbing,
            ),
            (
                "OtpFieldRoot",
                "mask_char",
                ExclusionReason::PartLevelOverride,
            ),
            ("OtpFieldRoot", "auto_submit", ExclusionReason::FormPlumbing),
            (
                "OtpFieldRoot",
                "auto_focus",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "OtpFieldRoot",
                "placeholder",
                ExclusionReason::PartLevelOverride,
            ),
            ("OtpFieldRoot", "name", ExclusionReason::FormPlumbing),
            ("OtpFieldRoot", "form", ExclusionReason::FormPlumbing),
            (
                "OtpFieldRoot",
                "input_class",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "OtpFieldRoot",
                "render_children",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "OtpFieldSeparator",
                "orientation",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "OtpFieldSeparator",
                "decorative",
                ExclusionReason::PartLevelOverride,
            ),
        ],
    });

    // Slider
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "slider",
        story_source: include_str!("../../../src/stories/slider_story.rs"),
        story_parts: &[
            "SliderRoot",
            "SliderControl",
            "SliderTrack",
            "SliderIndicator",
            "SliderThumb",
            "SliderLabel",
            "SliderValue",
            "SliderMark",
            "SliderMarkLabel",
        ],
        excluded_parts: &[("SliderThumbLabel", ExclusionReason::PartLevelOverride)],
        control_props: &[
            ("SliderRoot", "disabled", "slider", "disabled"),
            ("SliderRoot", "read_only", "slider", "read_only"),
            ("SliderRoot", "inverted", "slider", "inverted"),
            (
                "SliderRoot",
                "thumb_collision_behavior",
                "slider-range-slider",
                "collision_behavior",
            ),
            (
                "SliderRoot",
                "thumb_alignment",
                "slider-edge-alignment",
                "thumb_alignment",
            ),
        ],
        story_props: &[
            ("SliderRoot", "default_value"),
            ("SliderRoot", "min"),
            ("SliderRoot", "max"),
            ("SliderRoot", "step"),
            ("SliderRoot", "large_step"),
            ("SliderRoot", "orientation"),
            ("SliderThumb", "index"),
            ("SliderMark", "value"),
            ("SliderMarkLabel", "value"),
        ],
        wired_runtime_callbacks: &[
            ("SliderRoot", "on_value_change", "slider"),
            ("SliderRoot", "on_value_committed", "slider"),
        ],
        excluded_props: &[
            ("SliderRoot", "value", ExclusionReason::InteractiveState),
            (
                "SliderRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            ("SliderRoot", "on_value_commit", ExclusionReason::CompatAlias),
            ("SliderRoot", "steps", ExclusionReason::PartLevelOverride),
            (
                "SliderRoot",
                "min_steps_between_thumbs",
                ExclusionReason::CompatAlias,
            ),
            (
                "SliderRoot",
                "min_steps_between_values",
                ExclusionReason::BoundaryCollisionTuning,
            ),
            ("SliderRoot", "order_policy", ExclusionReason::CompatAlias),
            (
                "SliderRoot",
                "track_padding",
                ExclusionReason::BoundaryCollisionTuning,
            ),
            ("SliderRoot", "dir", ExclusionReason::GlobalPresentation),
            ("SliderRoot", "required", ExclusionReason::FormPlumbing),
            ("SliderRoot", "invalid", ExclusionReason::FormPlumbing),
            ("SliderRoot", "on_focus_out", ExclusionReason::EventCallback),
            ("SliderRoot", "name", ExclusionReason::FormPlumbing),
            ("SliderRoot", "form", ExclusionReason::FormPlumbing),
            ("SliderThumb", "invalid", ExclusionReason::PartLevelOverride),
            ("SliderValue", "render", ExclusionReason::PartLevelOverride),
            (
                "SliderMarkLabel",
                "position",
                ExclusionReason::PartLevelOverride,
            ),
        ],
    });

    // Rating Group
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "rating-group",
        story_source: include_str!("../../../src/stories/rating_group_story.rs"),
        story_parts: &["RatingGroupRoot", "RatingGroupItem"],
        excluded_parts: &[],
        control_props: &[
            ("RatingGroupRoot", "allow_half", "rating-group", "allow_half"),
            (
                "RatingGroupRoot",
                "hover_preview",
                "rating-group",
                "hover_preview",
            ),
            ("RatingGroupRoot", "disabled", "rating-group", "disabled"),
            ("RatingGroupRoot", "read_only", "rating-group", "read_only"),
            ("RatingGroupRoot", "required", "rating-group", "required"),
            ("RatingGroupRoot", "invalid", "rating-group", "invalid"),
        ],
        story_props: &[
            ("RatingGroupRoot", "default_value"),
            ("RatingGroupRoot", "max"),
            ("RatingGroupRoot", "render_items"),
            ("RatingGroupItem", "index"),
        ],
        wired_runtime_callbacks: &[("RatingGroupRoot", "on_value_change", "rating-group")],
        excluded_props: &[
            ("RatingGroupRoot", "value", ExclusionReason::InteractiveState),
            (
                "RatingGroupRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "RatingGroupRoot",
                "min",
                ExclusionReason::BoundaryCollisionTuning,
            ),
            (
                "RatingGroupRoot",
                "orientation",
                ExclusionReason::GlobalPresentation,
            ),
            (
                "RatingGroupRoot",
                "dir",
                ExclusionReason::GlobalPresentation,
            ),
            ("RatingGroupRoot", "name", ExclusionReason::FormPlumbing),
            ("RatingGroupRoot", "form", ExclusionReason::FormPlumbing),
            (
                "RatingGroupRoot",
                "on_pointer_leave",
                ExclusionReason::EventCallback,
            ),
            (
                "RatingGroupItem",
                "disabled",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "RatingGroupItem",
                "on_pointer_move",
                ExclusionReason::EventCallback,
            ),
        ],
    });
}
