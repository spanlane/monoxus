use super::{ComponentCoverageSpec, ExclusionReason, verify_component_coverage};

pub(super) fn verify() {
    // Carousel
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "carousel",
        story_source: include_str!("../../../src/stories/carousel_story.rs"),
        story_parts: &[
            "CarouselRoot",
            "CarouselViewport",
            "CarouselContent",
            "CarouselItem",
            "CarouselPrevious",
            "CarouselNext",
            "CarouselPlayToggle",
            "CarouselIndicatorGroup",
            "CarouselIndicator",
        ],
        excluded_parts: &[],
        control_props: &[
            ("CarouselRoot", "loop_slides", "carousel", "loop_slides"),
            ("CarouselRoot", "disabled", "carousel", "disabled"),
        ],
        story_props: &[
            ("CarouselRoot", "opts"),
            ("CarouselRoot", "orientation"),
            ("CarouselItem", "index"),
            ("CarouselIndicator", "index"),
        ],
        wired_runtime_callbacks: &[("CarouselRoot", "on_select", "carousel")],
        excluded_props: &[
            ("CarouselRoot", "dir", ExclusionReason::GlobalPresentation),
            (
                "CarouselRoot",
                "slide_count",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CarouselRoot",
                "set_api",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            ("CarouselRoot", "on_key_down", ExclusionReason::EventCallback),
            (
                "CarouselContent",
                "viewport_class",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CarouselContent",
                "viewport_style",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "CarouselItem",
                "in_view",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "CarouselPrevious",
                "disabled",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "CarouselPrevious",
                "on_click",
                ExclusionReason::EventCallback,
            ),
            (
                "CarouselNext",
                "disabled",
                ExclusionReason::PartLevelOverride,
            ),
            ("CarouselNext", "on_click", ExclusionReason::EventCallback),
            (
                "CarouselPlayToggle",
                "on_click",
                ExclusionReason::EventCallback,
            ),
            (
                "CarouselIndicatorGroup",
                "on_key_down",
                ExclusionReason::EventCallback,
            ),
            (
                "CarouselIndicator",
                "jump",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "CarouselIndicator",
                "on_click",
                ExclusionReason::EventCallback,
            ),
        ],
    });

    // Pagination
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "pagination",
        story_source: include_str!("../../../src/stories/pagination_story.rs"),
        story_parts: &[
            "PaginationRoot",
            "PaginationPage",
            "PaginationPrevButton",
            "PaginationNextButton",
        ],
        excluded_parts: &[],
        control_props: &[
            ("PaginationRoot", "loop_focus", "pagination", "loop_focus"),
            ("PaginationRoot", "orientation", "pagination", "orientation"),
        ],
        story_props: &[
            ("PaginationRoot", "count"),
            ("PaginationRoot", "per_page"),
            ("PaginationRoot", "sibling_count"),
            ("PaginationRoot", "default_page"),
            ("PaginationRoot", "render_children"),
            ("PaginationPage", "page"),
        ],
        wired_runtime_callbacks: &[("PaginationRoot", "on_page_change", "pagination")],
        excluded_props: &[
            ("PaginationRoot", "page", ExclusionReason::InteractiveState),
            (
                "PaginationRoot",
                "on_page_change_details",
                ExclusionReason::EventCallback,
            ),
            ("PaginationRoot", "dir", ExclusionReason::GlobalPresentation),
            (
                "PaginationPage",
                "disabled",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "PaginationPrevButton",
                "disabled",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "PaginationNextButton",
                "disabled",
                ExclusionReason::PartLevelOverride,
            ),
        ],
    });

    // Resizable
    verify_component_coverage(&ComponentCoverageSpec {
        slug: "resizable",
        story_source: include_str!("../../../src/stories/resizable_story.rs"),
        story_parts: &["ResizablePanelGroup", "ResizablePanel", "ResizableHandle"],
        excluded_parts: &[],
        control_props: &[
            ("ResizablePanelGroup", "disabled", "resizable", "disabled"),
            ("ResizablePanel", "collapsible", "resizable", "collapsible"),
        ],
        story_props: &[
            ("ResizablePanelGroup", "orientation"),
            ("ResizablePanel", "default_size"),
            ("ResizablePanel", "min_size"),
            ("ResizablePanel", "collapsed_size"),
        ],
        wired_runtime_callbacks: &[("ResizablePanelGroup", "on_layout_change", "resizable")],
        excluded_props: &[
            (
                "ResizablePanelGroup",
                "direction",
                ExclusionReason::GlobalPresentation,
            ),
            (
                "ResizablePanelGroup",
                "layout",
                ExclusionReason::InteractiveState,
            ),
            (
                "ResizablePanelGroup",
                "default_layout",
                ExclusionReason::InteractiveState,
            ),
            (
                "ResizablePanelGroup",
                "auto_save_id",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "ResizablePanelGroup",
                "storage",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "ResizablePanelGroup",
                "on_layout_commit",
                ExclusionReason::EventCallback,
            ),
            (
                "ResizablePanelGroup",
                "step",
                ExclusionReason::BoundaryCollisionTuning,
            ),
            (
                "ResizablePanelGroup",
                "large_step",
                ExclusionReason::BoundaryCollisionTuning,
            ),
            (
                "ResizablePanel",
                "order",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "ResizablePanel",
                "max_size",
                ExclusionReason::BoundaryCollisionTuning,
            ),
            (
                "ResizablePanel",
                "on_collapse",
                ExclusionReason::EventCallback,
            ),
            (
                "ResizablePanel",
                "on_expand",
                ExclusionReason::EventCallback,
            ),
            (
                "ResizablePanel",
                "on_resize",
                ExclusionReason::EventCallback,
            ),
            (
                "ResizableHandle",
                "order",
                ExclusionReason::DomOrPortalPlumbing,
            ),
            (
                "ResizableHandle",
                "disabled",
                ExclusionReason::PartLevelOverride,
            ),
            (
                "ResizableHandle",
                "on_dragging",
                ExclusionReason::EventCallback,
            ),
        ],
    });
}
