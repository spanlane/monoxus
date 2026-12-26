use super::{ComponentCoverageSpec, ExclusionReason, verify_component_coverage};

pub(super) fn verify() {
    // Command
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "command",
        story_source: include_str!("../../../src/stories/command_story.rs"),
        story_parts: &[
            "CommandRoot",
            "CommandDialog",
            "CommandInput",
            "CommandList",
            "CommandViewport",
            "CommandEmpty",
            "CommandGroup",
            "CommandGroupHeading",
            "CommandGroupItems",
            "CommandItem",
            "CommandSeparator",
        ],
        excluded_parts: &[
            ("CommandLoading", ExclusionReason::PartLevelOverride),
            ("CommandLinkItem", ExclusionReason::PartLevelOverride),
        ],
        control_props: &[
            ("CommandRoot", "loop_focus", "command", "loop_focus"),
            ("CommandRoot", "vim_bindings", "command", "vim_bindings"),
            ("CommandRoot", "should_filter", "command", "should_filter"),
            (
                "CommandRoot",
                "disable_pointer_selection",
                "command",
                "disable_pointer_selection",
            ),
            (
                "CommandDialog",
                "auto_focus_input",
                "command-dialog",
                "auto_focus_input",
            ),
            (
                "CommandDialog",
                "loop_focus",
                "command-dialog",
                "loop_focus",
            ),
            ("CommandInput", "disabled", "command", "input_disabled"),
        ],
        story_props: &[
            ("CommandRoot", "label"),
            ("CommandDialog", "open"),
            ("CommandDialog", "overlay_class"),
            ("CommandDialog", "content_class"),
            ("CommandGroup", "value"),
            ("CommandItem", "value"),
            ("CommandItem", "keywords"),
        ],
        wired_runtime_callbacks: &[
            ("CommandRoot", "on_value_change", "command"),
            ("CommandDialog", "on_open_change", "command-dialog"),
            ("CommandItem", "on_select", "command"),
        ],
        excluded_props: &[
            ("CommandRoot", "value", ExclusionReason::InteractiveState),
            (
                "CommandRoot",
                "default_value",
                ExclusionReason::InteractiveState,
            ),
            (
                "CommandRoot",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "CommandRoot",
                "on_state_change",
                ExclusionReason::EventCallback,
            ),
            ("CommandRoot", "filter", ExclusionReason::PartLevelOverride),
            (
                "CommandRoot",
                "disable_initial_scroll",
                ExclusionReason::BoundaryCollisionTuning,
            ),
            ("CommandRoot", "columns", ExclusionReason::PartLevelOverride),
            (
                "CommandDialog",
                "default_open",
                ExclusionReason::InteractiveState,
            ),
            (
                "CommandDialog",
                "on_open_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "CommandDialog",
                "title",
                ExclusionReason::ScreenReaderOnly,
            ),
            (
                "CommandDialog",
                "description",
                ExclusionReason::ScreenReaderOnly,
            ),
            (
                "CommandDialog",
                "portal_host",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandDialog",
                "overlay_style",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandDialog",
                "positioner_class",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandDialog",
                "positioner_style",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandDialog",
                "content_id",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandDialog",
                "content_style",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandDialog",
                "close_focus",
                ExclusionReason::BoundaryCollisionTuning,
            ),
            (
                "CommandDialog",
                "on_close_auto_focus",
                ExclusionReason::EventCallback,
            ),
            ("CommandDialog", "value", ExclusionReason::InteractiveState),
            (
                "CommandDialog",
                "default_value",
                ExclusionReason::InteractiveState,
            ),
            (
                "CommandDialog",
                "on_value_change",
                ExclusionReason::EventCallback,
            ),
            (
                "CommandDialog",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "CommandDialog",
                "on_state_change",
                ExclusionReason::EventCallback,
            ),
            (
                "CommandDialog",
                "label",
                ExclusionReason::ScreenReaderOnly,
            ),
            (
                "CommandDialog",
                "should_filter",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "CommandDialog",
                "filter",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "CommandDialog",
                "vim_bindings",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "CommandDialog",
                "disable_pointer_selection",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "CommandDialog",
                "disable_initial_scroll",
                ExclusionReason::BoundaryCollisionTuning,
            ),
            (
                "CommandDialog",
                "columns",
                ExclusionReason::PartLevelOverride,
            ),
            ("CommandInput", "value", ExclusionReason::InteractiveState),
            (
                "CommandInput",
                "default_value",
                ExclusionReason::InteractiveState,
            ),
            (
                "CommandInput",
                "on_value_change",
                ExclusionReason::EventCallback,
            ),
            (
                "CommandInput",
                "on_value_change_details",
                ExclusionReason::EventCallback,
            ),
            (
                "CommandInput",
                "auto_focus",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandEmpty",
                "force_mount",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandGroup",
                "force_mount",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandItem",
                "disabled",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "CommandItem",
                "force_mount",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CommandSeparator",
                "force_mount",
                ExclusionReason::DomOrPortalPlumbing,
            ),
        ],
    });
}
