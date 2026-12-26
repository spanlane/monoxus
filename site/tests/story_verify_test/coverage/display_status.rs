use super::{ComponentCoverageSpec, ExclusionReason, verify_component_coverage};

pub(super) fn verify() {
    // Avatar
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "avatar",
        story_source: include_str!("../../../src/stories/avatar_story.rs"),
        story_parts: &["AvatarRoot", "AvatarImage", "AvatarFallback"],
        excluded_parts: &[],
        control_props: &[
            ("AvatarImage", "keep_mounted", "avatar", "keep_mounted"),
            ("AvatarFallback", "delay", "avatar", "delay"),
        ],
        story_props: &[("AvatarImage", "src")],
        wired_runtime_callbacks: &[("AvatarImage", "on_loading_status_change", "avatar")],
        excluded_props: &[
            (
                "AvatarRoot",
                "loading_status",
                ExclusionReason::InteractiveState,
            ),
            ("AvatarFallback", "delay_ms", ExclusionReason::CompatAlias),
        ],
    });

    // Meter
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "meter",
        story_source: include_str!("../../../src/stories/meter_story.rs"),
        story_parts: &[
            "MeterRoot",
            "MeterLabel",
            "MeterValue",
            "MeterTrack",
            "MeterIndicator",
        ],
        excluded_parts: &[],
        control_props: &[
            ("MeterRoot", "value", "meter", "value"),
            ("MeterRoot", "min", "meter", "min"),
            ("MeterRoot", "max", "meter", "max"),
        ],
        story_props: &[],
        wired_runtime_callbacks: &[],
        excluded_props: &[
            (
                "MeterRoot",
                "get_aria_value_text",
                ExclusionReason::ScreenReaderOnly,
            ),
            (
                "MeterValue",
                "render",
                ExclusionReason::PartLevelOverride,
            ),
        ],
    });

    // Progress
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "progress",
        story_source: include_str!("../../../src/stories/progress_story.rs"),
        story_parts: &[
            "ProgressRoot",
            "ProgressLabel",
            "ProgressValue",
            "ProgressTrack",
            "ProgressIndicator",
        ],
        excluded_parts: &[],
        control_props: &[
            ("ProgressRoot", "value", "progress", "value"),
            ("ProgressRoot", "min", "progress", "min"),
            ("ProgressRoot", "max", "progress", "max"),
        ],
        story_props: &[],
        wired_runtime_callbacks: &[],
        excluded_props: &[
            (
                "ProgressRoot",
                "get_value_label",
                ExclusionReason::ScreenReaderOnly,
            ),
            (
                "ProgressRoot",
                "loaded_state_alias",
                ExclusionReason::CompatAlias,
            ),
            (
                "ProgressValue",
                "render",
                ExclusionReason::PartLevelOverride,
            ),
        ],
    });

    // Separator
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "separator",
        story_source: include_str!("../../../src/stories/separator_story.rs"),
        story_parts: &["Separator"],
        excluded_parts: &[],
        control_props: &[
            ("Separator", "orientation", "separator", "orientation"),
            ("Separator", "decorative", "separator", "decorative"),
        ],
        story_props: &[],
        wired_runtime_callbacks: &[],
        excluded_props: &[],
    });

    // Accessible Icon
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "accessible-icon",
        story_source: include_str!("../../../src/stories/accessible_icon_story.rs"),
        story_parts: &["AccessibleIcon"],
        excluded_parts: &[],
        control_props: &[("AccessibleIcon", "label", "accessible-icon", "label")],
        story_props: &[],
        wired_runtime_callbacks: &[],
        excluded_props: &[],
    });

    // Aspect Ratio
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "aspect-ratio",
        story_source: include_str!("../../../src/stories/aspect_ratio_story.rs"),
        story_parts: &["AspectRatio"],
        excluded_parts: &[],
        control_props: &[("AspectRatio", "ratio", "aspect-ratio", "ratio")],
        story_props: &[],
        wired_runtime_callbacks: &[],
        excluded_props: &[],
    });

    // Visually Hidden
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "visually-hidden",
        story_source: include_str!("../../../src/stories/visually_hidden_story.rs"),
        story_parts: &["VisuallyHidden"],
        excluded_parts: &[],
        control_props: &[],
        story_props: &[],
        wired_runtime_callbacks: &[],
        excluded_props: &[],
    });
}
