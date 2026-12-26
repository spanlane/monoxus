use super::{ComponentCoverageSpec, ExclusionReason::*, verify_component_coverage};

pub(super) fn verify() {
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "accordion",
        story_source: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/stories/accordion_story.rs")),
        story_parts: &[
            "AccordionRoot",
            "AccordionItem",
            "AccordionHeader",
            "AccordionTrigger",
            "AccordionPanel",
        ],
        excluded_parts: &[],
        control_props: &[
            ("AccordionRoot", "disabled", "accordion", "disabled"),
            ("AccordionRoot", "keep_mounted", "accordion", "keep_mounted"),
            ("AccordionRoot", "loop_focus", "accordion", "loop_focus"),
            (
                "AccordionRoot",
                "hidden_until_found",
                "accordion-hidden-until-found",
                "hidden_until_found",
            ),
            ("AccordionItem", "disabled", "accordion", "item_disabled"),
            (
                "AccordionTrigger",
                "disabled",
                "accordion",
                "trigger_disabled",
            ),
        ],
        story_props: &[("AccordionRoot", "multiple")],
        wired_runtime_callbacks: &[
            ("AccordionRoot", "on_value_change", "accordion"),
            ("AccordionRoot", "on_values_change", "accordion-multiple"),
        ],
        excluded_props: &[
            ("AccordionRoot", "mode", CompatAlias),
            ("AccordionRoot", "orientation", GlobalPresentation),
            ("AccordionRoot", "dir", GlobalPresentation),
            ("AccordionRoot", "value", InteractiveState),
            ("AccordionRoot", "default_value", InteractiveState),
            ("AccordionRoot", "values", InteractiveState),
            ("AccordionRoot", "default_values", InteractiveState),
            ("AccordionRoot", "on_value_change_details", EventCallback),
            ("AccordionRoot", "on_values_change_details", EventCallback),
            ("AccordionItem", "value", InteractiveState),
            ("AccordionItem", "on_open_change", EventCallback),
            ("AccordionHeader", "level", GlobalPresentation),
            ("AccordionPanel", "force_mount", DomOrPortalPlumbing),
            ("AccordionPanel", "keep_mounted", PartLevelOverride),
            ("AccordionPanel", "hidden_until_found", PartLevelOverride),
        ],
    });

    verify_component_coverage(&ComponentCoverageSpec {
        slug: "collapsible",
        story_source: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/stories/collapsible_story.rs")),
        story_parts: &[
            "CollapsibleRoot",
            "CollapsibleTrigger",
            "CollapsiblePanel",
        ],
        excluded_parts: &[],
        control_props: &[
            ("CollapsibleRoot", "disabled", "collapsible", "disabled"),
            (
                "CollapsibleTrigger",
                "disabled",
                "collapsible",
                "trigger_disabled",
            ),
            (
                "CollapsiblePanel",
                "keep_mounted",
                "collapsible",
                "keep_mounted",
            ),
            (
                "CollapsiblePanel",
                "hidden_until_found",
                "collapsible",
                "hidden_until_found",
            ),
        ],
        story_props: &[],
        wired_runtime_callbacks: &[("CollapsibleRoot", "on_open_change", "collapsible")],
        excluded_props: &[
            ("CollapsibleRoot", "open", InteractiveState),
            ("CollapsibleRoot", "default_open", InteractiveState),
            ("CollapsibleRoot", "on_open_change_details", EventCallback),
            ("CollapsiblePanel", "force_mount", DomOrPortalPlumbing),
        ],
    });

    verify_component_coverage(&ComponentCoverageSpec {
        slug: "button",
        story_source: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/stories/button_story.rs")),
        story_parts: &["Button"],
        excluded_parts: &[],
        control_props: &[
            ("Button", "disabled", "button", "disabled"),
            ("Button", "pending", "button", "pending"),
            (
                "Button",
                "focusable_when_disabled",
                "button",
                "focusable_when_disabled",
            ),
        ],
        story_props: &[("Button", "href"), ("Button", "on_action")],
        wired_runtime_callbacks: &[("Button", "on_press", "button")],
        excluded_props: &[
            ("Button", "r#type", FormPlumbing),
            ("Button", "pending_announcement", ScreenReaderOnly),
            ("Button", "on_click", EventCallback),
            ("Button", "on_key_down", EventCallback),
        ],
    });

    verify_component_coverage(&ComponentCoverageSpec {
        slug: "tabs",
        story_source: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/stories/tabs_story.rs")),
        story_parts: &[
            "TabsRoot",
            "TabsList",
            "TabsTab",
            "TabsIndicator",
            "TabsPanel",
        ],
        excluded_parts: &[],
        control_props: &[
            ("TabsRoot", "orientation", "tabs", "orientation"),
            ("TabsRoot", "disabled", "tabs", "disabled"),
            ("TabsList", "activate_on_focus", "tabs", "activate_on_focus"),
            ("TabsList", "loop_focus", "tabs", "loop_focus"),
            ("TabsTab", "disabled", "tabs", "third_tab_disabled"),
            ("TabsPanel", "keep_mounted", "tabs", "keep_mounted"),
        ],
        story_props: &[
            ("TabsRoot", "default_value"),
            ("TabsTab", "value"),
            ("TabsPanel", "value"),
        ],
        wired_runtime_callbacks: &[("TabsRoot", "on_value_change", "tabs")],
        excluded_props: &[
            ("TabsRoot", "value", InteractiveState),
            ("TabsRoot", "on_value_change_details", EventCallback),
            ("TabsRoot", "dir", GlobalPresentation),
            ("TabsRoot", "activation_mode", CompatAlias),
            ("TabsTab", "native_button", DomOrPortalPlumbing),
            ("TabsPanel", "force_mount", CompatAlias),
        ],
    });

    verify_component_coverage(&ComponentCoverageSpec {
        slug: "toolbar",
        story_source: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/stories/toolbar_story.rs")),
        story_parts: &[
            "ToolbarRoot",
            "ToolbarButton",
            "ToolbarLink",
            "ToolbarSeparator",
            "ToolbarGroup",
        ],
        excluded_parts: &[("ToolbarInput", PartLevelOverride)],
        control_props: &[
            ("ToolbarRoot", "orientation", "toolbar", "orientation"),
            ("ToolbarRoot", "loop_focus", "toolbar", "loop_focus"),
            ("ToolbarRoot", "disabled", "toolbar", "disabled"),
            ("ToolbarButton", "disabled", "toolbar", "button_disabled"),
            (
                "ToolbarButton",
                "focusable_when_disabled",
                "toolbar",
                "focusable_when_disabled",
            ),
            ("ToolbarGroup", "disabled", "toolbar", "group_disabled"),
        ],
        story_props: &[("ToolbarLink", "href")],
        wired_runtime_callbacks: &[],
        excluded_props: &[
            ("ToolbarRoot", "dir", GlobalPresentation),
            ("ToolbarButton", "value", DomOrPortalPlumbing),
            ("ToolbarLink", "value", DomOrPortalPlumbing),
            ("ToolbarSeparator", "decorative", ScreenReaderOnly),
            ("ToolbarSeparator", "orientation", PartLevelOverride),
        ],
    });
}
