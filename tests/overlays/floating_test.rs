#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::overlay::{FloatingLayer, PlacementAlign, PlacementSide, Rect, Size};
use monoxus_dom_overlays::tooltip::{Tooltip, TooltipPart};
use monoxus_dom_overlays_core::popover::{Popover, PopoverPart};


#[test]
fn positioned_overlay_family_boundary_matches_the_phase_3_2_inventory() {
    let popover_parts: Vec<_> = Popover::parts().iter().map(PopoverPart::as_str).collect();
    let tooltip_parts: Vec<_> = Tooltip::parts().iter().map(TooltipPart::as_str).collect();

    assert_eq!(
        popover_parts,
        vec![
            "root",
            "trigger",
            "portal",
            "backdrop",
            "positioner",
            "popup",
            "viewport",
            "content",
            "arrow",
            "anchor",
            "close",
            "title",
            "description"
        ],
    );
    assert_eq!(
        tooltip_parts,
        vec![
            "root",
            "trigger",
            "portal",
            "positioner",
            "popup",
            "viewport",
            "content",
            "arrow",
            "provider"
        ],
    );

    for omitted in [
        "overlay",
        "header",
        "footer",
        "hover-card",
        "context-menu",
        "dropdown-menu",
        "select",
        "combobox",
    ] {
        assert!(!popover_parts.contains(&omitted));
        assert!(!tooltip_parts.contains(&omitted));
    }
}


#[test]
fn floating_layers_flip_and_publish_runtime_arrow_contracts() {
    let flipped = FloatingLayer::new(PlacementSide::Top)
        .with_align(PlacementAlign::Start)
        .with_side_offset(8.0)
        .position_with_available_size(
            Rect::new(24.0, 8.0, 120.0, 38.0),
            Size::new(184.0, 72.0),
            Size::new(240.0, 140.0),
        );
    let constrained = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Center)
        .with_side_offset(8.0)
        .position_with_available_size(
            Rect::new(0.0, 30.0, 16.0, 20.0),
            Size::new(100.0, 40.0),
            Size::new(120.0, 120.0),
        );

    assert_eq!(flipped.side(), PlacementSide::Bottom);
    assert_eq!(flipped.align(), PlacementAlign::Start);
    assert_eq!(flipped.geometry().x(), 24.0);
    assert_eq!(flipped.geometry().y(), 54.0);
    assert_eq!(flipped.arrow().x(), Some(60.0));
    assert_eq!(flipped.arrow().y(), None);
    assert!(!flipped.arrow().hidden());
    assert!(!flipped.reference_hidden());

    assert_eq!(constrained.side(), PlacementSide::Bottom);
    assert!(constrained.arrow().hidden());
    assert_eq!(constrained.arrow().x(), None);
    assert_eq!(constrained.arrow().y(), None);
    assert!(!constrained.reference_hidden());
}

#[test]
fn floating_layers_can_flag_detached_references_for_hidden_popovers() {
    let hidden = FloatingLayer::new(PlacementSide::Bottom)
        .with_hide_when_detached(true)
        .position_with_available_size(
            Rect::new(24.0, -80.0, 120.0, 38.0),
            Size::new(184.0, 72.0),
            Size::new(240.0, 140.0),
        );
    let still_visible = FloatingLayer::new(PlacementSide::Bottom)
        .with_hide_when_detached(true)
        .position_with_available_size(
            Rect::new(24.0, -8.0, 120.0, 38.0),
            Size::new(184.0, 72.0),
            Size::new(240.0, 140.0),
        );

    assert!(hidden.reference_hidden());
    assert!(hidden.arrow().hidden());
    assert_eq!(hidden.arrow().x(), None);
    assert_eq!(hidden.arrow().y(), None);
    assert!(!still_visible.reference_hidden());
}

#[test]
fn floating_layers_keep_attached_popovers_following_anchors_offscreen() {
    let placement = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(12.0)
        .position_with_available_size(
            Rect::new(24.0, -198.0, 120.0, 35.0),
            Size::new(184.0, 209.0),
            Size::new(1280.0, 720.0),
        );

    assert_eq!(placement.side(), PlacementSide::Bottom);
    assert!(placement.geometry().y() < 0.0);
    assert_eq!(placement.geometry().y(), -151.0);
    assert!(!placement.reference_hidden());
}

#[component]
fn FloatingHandleFrame0Probe(
    position_method: monoxus::foundation::overlay::FloatingPositionMethod,
    adaptive_origin: bool,
    captured_style: Rc<RefCell<String>>,
) -> Element {
    use monoxus::foundation::overlay::{FloatingMonitorSpec, use_floating_layer};

    let mut spec = FloatingMonitorSpec::new("f0-anchor", "f0-content")
        .with_wrapper_id("f0-wrapper");
    spec.position_method = position_method;
    spec.adaptive_origin = adaptive_origin;

    let handle = use_floating_layer(false, spec, None);
    *captured_style.borrow_mut() = handle.wrapper_style();
    rsx! {}
}

#[test]
fn test_floating_handle_frame0_wrapper_style_matches_position_method() {
    use monoxus::foundation::overlay::FloatingPositionMethod;

    for (method, adaptive, expected_prefix) in [
        (FloatingPositionMethod::Absolute, false, "position: absolute;"),
        (FloatingPositionMethod::Fixed, false, "position: fixed;"),
        (FloatingPositionMethod::Absolute, true, "position: absolute;"),
        (FloatingPositionMethod::Fixed, true, "position: fixed;"),
    ] {
        let captured_style = Rc::new(RefCell::new(String::new()));
        let mut dom = VirtualDom::new_with_props(
            FloatingHandleFrame0Probe,
            FloatingHandleFrame0ProbeProps {
                position_method: method,
                adaptive_origin: adaptive,
                captured_style: captured_style.clone(),
            },
        );
        dom.rebuild_in_place();

        let style = captured_style.borrow().clone();
        assert!(
            style.starts_with(expected_prefix),
            "method={method:?} adaptive={adaptive}: expected `{expected_prefix}`, got: {style}"
        );
        assert!(
            style.contains("visibility: hidden; pointer-events: none;"),
            "method={method:?} adaptive={adaptive}: expected hidden measuring style, got: {style}"
        );
    }
}

#[component]
fn FloatingHandleFrame0AdaptiveProbe(
    position_method_override: Option<monoxus::foundation::overlay::FloatingPositionMethod>,
    captured_style: Rc<RefCell<String>>,
) -> Element {
    use monoxus::foundation::overlay::{FloatingMonitorSpec, use_floating_layer};

    // Simulate Frame 0 before Root flushes `spec.adaptive_origin = true`.
    let spec = FloatingMonitorSpec::new("f0-anchor", "f0-content").with_wrapper_id("f0-wrapper");
    assert!(!spec.adaptive_origin);

    let handle = use_floating_layer(false, spec, None);
    *captured_style.borrow_mut() = handle.wrapper_style_adaptive(position_method_override);
    rsx! {}
}

#[test]
fn test_floating_handle_frame0_wrapper_style_adaptive_omits_max_content() {
    use monoxus::foundation::overlay::FloatingPositionMethod;

    for method_override in [
        None,
        Some(FloatingPositionMethod::Absolute),
        Some(FloatingPositionMethod::Fixed),
    ] {
        let captured_style = Rc::new(RefCell::new(String::new()));
        let mut dom = VirtualDom::new_with_props(
            FloatingHandleFrame0AdaptiveProbe,
            FloatingHandleFrame0AdaptiveProbeProps {
                position_method_override: method_override,
                captured_style: captured_style.clone(),
            },
        );
        dom.rebuild_in_place();

        let style = captured_style.borrow().clone();
        assert!(
            !style.contains("width: max-content"),
            "override={method_override:?}: Frame-0 adaptive style must never emit width: max-content, got: {style}"
        );
        assert!(
            !style.contains("min-width: max-content"),
            "override={method_override:?}: Frame-0 adaptive style must never emit min-width: max-content, got: {style}"
        );
        assert!(
            style.contains("right: auto;") && style.contains("bottom: auto;"),
            "override={method_override:?}: Frame-0 adaptive style must reset opposite insets, got: {style}"
        );
    }
}


#[cfg(feature = "native")]
mod native_floating_tests {
    use crate::common::native_fixture::*;
    use crate::playground_fixtures::playground_popover;
    use dioxus::prelude::*;

    #[test]
    fn test_native_double_correction_invariants() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        use floating_rs::compute_coords_from_placement;
        use floating_rs::geometry::{ElementOrVirtual, ElementRects, Placement, Rect, Strategy};
        use floating_rs::types::{GetElementRectsArgs, Platform};
        use oxidase::floating::FloatingPlatform;
        use oxidase::floating::native::NativeFloatingPlatform;

        // 1. Invariant 1: compute_coords_from_placement ignores floating.x / floating.y across all 12 placements and directions
        let reference = Rect {
            x: 150.0,
            y: 220.0,
            width: 100.0,
            height: 40.0,
        };

        let all_placements = [
            Placement::Top,
            Placement::TopStart,
            Placement::TopEnd,
            Placement::Right,
            Placement::RightStart,
            Placement::RightEnd,
            Placement::Bottom,
            Placement::BottomStart,
            Placement::BottomEnd,
            Placement::Left,
            Placement::LeftStart,
            Placement::LeftEnd,
        ];

        let rtl_options = [None, Some(false), Some(true)];

        let floating_variations = [
            Rect {
                x: 0.0,
                y: 0.0,
                width: 80.0,
                height: 60.0,
            },
            Rect {
                x: 50.0,
                y: 120.0,
                width: 80.0,
                height: 60.0,
            },
            Rect {
                x: -300.0,
                y: -450.0,
                width: 80.0,
                height: 60.0,
            },
            Rect {
                x: 12345.0,
                y: -98765.0,
                width: 80.0,
                height: 60.0,
            },
        ];

        for &placement in &all_placements {
            for &rtl in &rtl_options {
                let canonical_rects = ElementRects {
                    reference,
                    floating: floating_variations[0],
                };
                let canonical_coords = compute_coords_from_placement(&canonical_rects, placement, rtl);

                for &varied_floating in &floating_variations[1..] {
                    let varied_rects = ElementRects {
                        reference,
                        floating: varied_floating,
                    };
                    let varied_coords = compute_coords_from_placement(&varied_rects, placement, rtl);
                    assert_eq!(
                        canonical_coords, varied_coords,
                        "compute_coords_from_placement must ignore floating.x/y for placement={:?}, rtl={:?}",
                        placement, rtl
                    );
                }
            }
        }

        // 2. Invariant 2: NativeFloatingPlatform::get_element_rects produces floating.x == 0.0 and floating.y == 0.0 for Strategy::Fixed
        #[component]
        fn FloatingFixedScenario() -> Element {
            rsx! {
                div {
                    id: "fixed-root",
                    style: "width: 800px; height: 600px; position: relative;",
                    button {
                        id: "ref-target",
                        style: "position: absolute; left: 150px; top: 220px; width: 100px; height: 40px;",
                        "Reference"
                    }
                    div {
                        id: "float-target",
                        style: "position: fixed; left: 400px; top: 500px; width: 80px; height: 60px;",
                        "Floating"
                    }
                }
            }
        }

        let harness = mount_native_scenario(FloatingFixedScenario);
        let platform = NativeFloatingPlatform::new(harness.doc.inner.clone());

        let rects_from_fp =
            FloatingPlatform::get_element_rects(&platform, "ref-target", "float-target")
                .expect("FloatingPlatform::get_element_rects must succeed");
        assert_eq!(
            rects_from_fp.floating.x, 0.0,
            "FloatingPlatform floating.x must be 0.0 to prevent double-correction under Strategy::Fixed"
        );
        assert_eq!(
            rects_from_fp.floating.y, 0.0,
            "FloatingPlatform floating.y must be 0.0 to prevent double-correction under Strategy::Fixed"
        );
        assert_eq!(rects_from_fp.floating.width, 80.0);
        assert_eq!(rects_from_fp.floating.height, 60.0);

        let ref_node = harness.node("#ref-target");
        let float_node = harness.node("#float-target");
        let rects_from_node_platform = Platform::<blitz_dom::NodeId, ()>::get_element_rects(
            &platform,
            GetElementRectsArgs {
                reference: ElementOrVirtual::Element(&ref_node),
                floating: &float_node,
                strategy: Strategy::Fixed,
            },
        );
        assert_eq!(
            rects_from_node_platform.floating.x, 0.0,
            "Platform<NodeId> floating.x must be 0.0 to prevent double-correction under Strategy::Fixed"
        );
        assert_eq!(
            rects_from_node_platform.floating.y, 0.0,
            "Platform<NodeId> floating.y must be 0.0 to prevent double-correction under Strategy::Fixed"
        );
        assert_eq!(rects_from_node_platform.floating.width, 80.0);
        assert_eq!(rects_from_node_platform.floating.height, 60.0);
    }
}
