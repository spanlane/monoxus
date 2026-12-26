use super::{ComponentCoverageSpec, ExclusionReason, verify_component_coverage};

pub(super) fn verify() {
    // Checkbox
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "checkbox",
        story_source: include_str!("../../../src/stories/checkbox_story.rs"),
        story_parts: &[
            "CheckboxRoot",
            "CheckboxIndicator",
            "CheckboxGroup",
            "CheckboxGroupLabel",
        ],
        excluded_parts: &[],
        control_props: &[
            ("CheckboxRoot", "disabled", "checkbox", "disabled"),
            ("CheckboxRoot", "read_only", "checkbox", "read_only"),
            ("CheckboxRoot", "invalid", "checkbox", "invalid"),
            ("CheckboxRoot", "indeterminate", "checkbox", "indeterminate"),
            ("CheckboxIndicator", "keep_mounted", "checkbox", "keep_mounted"),
            ("CheckboxGroup", "disabled", "checkbox-group", "group_disabled"),
            ("CheckboxGroup", "read_only", "checkbox-group", "group_read_only"),
            ("CheckboxGroup", "invalid", "checkbox-group", "group_invalid"),
        ],
        story_props: &[
            ("CheckboxRoot", "default_checked"),
            ("CheckboxRoot", "value"),
            ("CheckboxRoot", "parent"),
            ("CheckboxGroup", "default_values"),
            ("CheckboxGroup", "all_values"),
        ],
        wired_runtime_callbacks: &[
            ("CheckboxRoot", "on_checked_change", "checkbox"),
            ("CheckboxGroup", "on_values_change", "checkbox-group"),
        ],
        excluded_props: &[
            ("CheckboxRoot", "checked", ExclusionReason::InteractiveState),
            (
                "CheckboxRoot",
                "on_checked_change_details",
                ExclusionReason::EventCallback,
            ),
            ("CheckboxRoot", "required", ExclusionReason::FormPlumbing),
            ("CheckboxRoot", "name", ExclusionReason::FormPlumbing),
            ("CheckboxRoot", "form", ExclusionReason::FormPlumbing),
            (
                "CheckboxRoot",
                "unchecked_value",
                ExclusionReason::FormPlumbing,
            ),
            (
                "CheckboxRoot",
                "native_button",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CheckboxIndicator",
                "force_mount",
                ExclusionReason::CompatAlias,
            ),
            ("CheckboxGroup", "values", ExclusionReason::InteractiveState),
            (
                "CheckboxGroup",
                "on_values_change_details",
                ExclusionReason::EventCallback,
            ),
            ("CheckboxGroup", "name", ExclusionReason::FormPlumbing),
            ("CheckboxGroup", "form", ExclusionReason::FormPlumbing),
            ("CheckboxGroup", "required", ExclusionReason::FormPlumbing),
            (
                "CheckboxGroup",
                "on_focus_out",
                ExclusionReason::EventCallback,
            ),
        ],
    });

    // Radio Group
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "radio-group",
        story_source: include_str!("../../../src/stories/radio_group_story.rs"),
        story_parts: &["RadioGroupRoot", "RadioGroupItem", "RadioGroupIndicator"],
        excluded_parts: &[],
        control_props: &[
            ("RadioGroupRoot", "orientation", "radio-group", "orientation"),
            ("RadioGroupRoot", "disabled", "radio-group", "disabled"),
            ("RadioGroupRoot", "read_only", "radio-group", "read_only"),
            ("RadioGroupRoot", "invalid", "radio-group", "invalid"),
            ("RadioGroupRoot", "loop_focus", "radio-group", "loop_focus"),
            (
                "RadioGroupItem",
                "disabled",
                "radio-group",
                "third_item_disabled",
            ),
            (
                "RadioGroupIndicator",
                "keep_mounted",
                "radio-group",
                "keep_mounted",
            ),
        ],
        story_props: &[
            ("RadioGroupRoot", "default_value"),
            ("RadioGroupItem", "value"),
        ],
        wired_runtime_callbacks: &[("RadioGroupRoot", "on_value_change", "radio-group")],
        excluded_props: &[
            ("RadioGroupRoot", "value", ExclusionReason::InteractiveState),
            (
                "RadioGroupRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            ("RadioGroupRoot", "required", ExclusionReason::FormPlumbing),
            ("RadioGroupRoot", "name", ExclusionReason::FormPlumbing),
            ("RadioGroupRoot", "form", ExclusionReason::FormPlumbing),
            (
                "RadioGroupRoot",
                "autocomplete",
                ExclusionReason::FormPlumbing,
            ),
            (
                "RadioGroupRoot",
                "dir",
                ExclusionReason::GlobalPresentation,
            ),
            (
                "RadioGroupRoot",
                "on_focus_out",
                ExclusionReason::EventCallback,
            ),
            (
                "RadioGroupItem",
                "read_only",
                ExclusionReason::PartLevelOverride,
            ),
            ("RadioGroupItem", "required", ExclusionReason::FormPlumbing),
            (
                "RadioGroupItem",
                "native_button",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "RadioGroupIndicator",
                "force_mount",
                ExclusionReason::CompatAlias,
            ),
        ],
    });

    // Switch
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "switch",
        story_source: include_str!("../../../src/stories/switch_story.rs"),
        story_parts: &["SwitchRoot", "SwitchThumb"],
        excluded_parts: &[],
        control_props: &[
            ("SwitchRoot", "disabled", "switch", "disabled"),
            ("SwitchRoot", "read_only", "switch", "read_only"),
            ("SwitchRoot", "invalid", "switch", "invalid"),
        ],
        story_props: &[("SwitchRoot", "default_checked")],
        wired_runtime_callbacks: &[("SwitchRoot", "on_checked_change", "switch")],
        excluded_props: &[
            ("SwitchRoot", "checked", ExclusionReason::InteractiveState),
            (
                "SwitchRoot",
                "on_checked_change_details",
                ExclusionReason::EventCallback,
            ),
            ("SwitchRoot", "required", ExclusionReason::FormPlumbing),
            ("SwitchRoot", "name", ExclusionReason::FormPlumbing),
            ("SwitchRoot", "value", ExclusionReason::FormPlumbing),
            (
                "SwitchRoot",
                "unchecked_value",
                ExclusionReason::FormPlumbing,
            ),
            ("SwitchRoot", "form", ExclusionReason::FormPlumbing),
            (
                "SwitchRoot",
                "native_button",
                ExclusionReason::DomOrPortalPlumbing,
            ),
        ],
    });

    // Toggle
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "toggle",
        story_source: include_str!("../../../src/stories/toggle_story.rs"),
        story_parts: &["Toggle"],
        excluded_parts: &[],
        control_props: &[("Toggle", "disabled", "toggle", "disabled")],
        story_props: &[],
        wired_runtime_callbacks: &[("Toggle", "on_pressed_change", "toggle")],
        excluded_props: &[
            ("Toggle", "pressed", ExclusionReason::InteractiveState),
            (
                "Toggle",
                "default_pressed",
                ExclusionReason::InteractiveState,
            ),
            (
                "Toggle",
                "on_pressed_change_details",
                ExclusionReason::EventCallback,
            ),
            ("Toggle", "value", ExclusionReason::DomOrPortalPlumbing),
            (
                "Toggle",
                "native_button",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            ("Toggle", "invalid", ExclusionReason::FormPlumbing),
        ],
    });

    // Toggle Group
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "toggle-group",
        story_source: include_str!("../../../src/stories/toggle_group_story.rs"),
        story_parts: &["ToggleGroupRoot"],
        excluded_parts: &[],
        control_props: &[
            (
                "ToggleGroupRoot",
                "orientation",
                "toggle-group",
                "orientation",
            ),
            ("ToggleGroupRoot", "loop_focus", "toggle-group", "loop_focus"),
            ("ToggleGroupRoot", "disabled", "toggle-group", "disabled"),
        ],
        story_props: &[
            ("ToggleGroupRoot", "multiple"),
            ("ToggleGroupRoot", "default_value"),
            ("ToggleGroupRoot", "default_values"),
        ],
        wired_runtime_callbacks: &[
            ("ToggleGroupRoot", "on_value_change", "toggle-group"),
            (
                "ToggleGroupRoot",
                "on_values_change",
                "toggle-group-multiple",
            ),
        ],
        excluded_props: &[
            ("ToggleGroupRoot", "r#type", ExclusionReason::CompatAlias),
            ("ToggleGroupRoot", "value", ExclusionReason::InteractiveState),
            (
                "ToggleGroupRoot",
                "values",
                ExclusionReason::InteractiveState,
            ),
            (
                "ToggleGroupRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "ToggleGroupRoot",
                "on_values_change_details",
                ExclusionReason::EventCallback,
            ),
            ("ToggleGroupRoot", "invalid", ExclusionReason::FormPlumbing),
            (
                "ToggleGroupRoot",
                "roving_focus",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "ToggleGroupRoot",
                "dir",
                ExclusionReason::GlobalPresentation,
            ),
        ],
    });
}
