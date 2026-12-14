use dioxus::prelude::*;

pub use oxidase_floating_ui::RootBoundary;
pub use ui_sdk::foundation::overlay::floating::*;

thread_local! {
    static LAST_SIZE_AVAILABLE: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
}

fn capture_size_apply(apply: oxidase_floating_ui::middleware::ApplyState<String, ()>) {
    LAST_SIZE_AVAILABLE.with(|cell| {
        cell.set(Some((
            apply.available_width.max(0.0) as f32,
            apply.available_height.max(0.0) as f32,
        )));
    });
}

use crate::foundation::{
    browser::{
        FloatingAutoUpdateEvent, computed_z_index_for_element, get_element_computed_z_index,
        get_viewport_size, spawn_root_task, start_floating_auto_update_monitor,
    },
    compose::MountedHandle,
    shared::Direction,
    state::sync_signal,
};

use super::watcher::{WatcherSlot, use_watcher_slot};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OverlayAnchor<'a> {
    Element(&'a str),
    VirtualPoint {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        context_element_id: Option<&'a str>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct OverlayPositionConfig<'a> {
    pub anchor_id: &'a str,
    pub content_id: &'a str,
    pub arrow_id: Option<&'a str>,
    pub boundary_id: Option<&'a str>,
    pub side: PlacementSide,
    pub align: PlacementAlign,
    pub side_offset: f32,
    pub align_offset: f32,
    pub avoid_collisions: bool,
    pub collision_padding: f32,
    pub arrow_padding: f32,
    pub hide_when_detached: bool,
    pub sticky: bool,
    pub namespace: Option<&'a str>,
    pub position_method: FloatingPositionMethod,
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    pub shift_root_boundary: Option<RootBoundary>,
    pub limit_shift: bool,
    pub adaptive_origin: bool,
    pub emit_unprefixed_vars: bool,
    pub include_arrow_height_in_offset: bool,
}

impl<'a> OverlayPositionConfig<'a> {
    pub fn new(anchor_id: &'a str, content_id: &'a str) -> Self {
        Self {
            anchor_id,
            content_id,
            arrow_id: None,
            boundary_id: None,
            side: PlacementSide::Bottom,
            align: PlacementAlign::Center,
            side_offset: 0.0,
            align_offset: 0.0,
            avoid_collisions: true,
            collision_padding: 0.0,
            arrow_padding: 0.0,
            hide_when_detached: false,
            sticky: false,
            namespace: None,
            position_method: FloatingPositionMethod::Fixed,
            collision_avoidance: None,
            shift_root_boundary: None,
            limit_shift: true,
            adaptive_origin: false,
            emit_unprefixed_vars: false,
            include_arrow_height_in_offset: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VirtualOverlayPositionConfig<'a> {
    pub anchor: OverlayAnchor<'a>,
    pub content_id: &'a str,
    pub arrow_id: Option<&'a str>,
    pub boundary_id: Option<&'a str>,
    pub side: PlacementSide,
    pub align: PlacementAlign,
    pub side_offset: f32,
    pub align_offset: f32,
    pub avoid_collisions: bool,
    pub collision_padding: f32,
    pub arrow_padding: f32,
    pub hide_when_detached: bool,
    pub sticky: bool,
    pub namespace: Option<&'a str>,
    pub position_method: FloatingPositionMethod,
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    pub shift_root_boundary: Option<RootBoundary>,
    pub limit_shift: bool,
    pub adaptive_origin: bool,
    pub emit_unprefixed_vars: bool,
    pub include_arrow_height_in_offset: bool,
}

impl<'a> VirtualOverlayPositionConfig<'a> {
    pub fn new(anchor: OverlayAnchor<'a>, content_id: &'a str) -> Self {
        Self {
            anchor,
            content_id,
            arrow_id: None,
            boundary_id: None,
            side: PlacementSide::Bottom,
            align: PlacementAlign::Center,
            side_offset: 0.0,
            align_offset: 0.0,
            avoid_collisions: true,
            collision_padding: 0.0,
            arrow_padding: 0.0,
            hide_when_detached: false,
            sticky: false,
            namespace: None,
            position_method: FloatingPositionMethod::Fixed,
            collision_avoidance: None,
            shift_root_boundary: None,
            limit_shift: true,
            adaptive_origin: false,
            emit_unprefixed_vars: false,
            include_arrow_height_in_offset: true,
        }
    }
}

impl<'a> From<&OverlayPositionConfig<'a>> for VirtualOverlayPositionConfig<'a> {
    fn from(config: &OverlayPositionConfig<'a>) -> Self {
        Self {
            anchor: OverlayAnchor::Element(config.anchor_id),
            content_id: config.content_id,
            arrow_id: config.arrow_id,
            boundary_id: config.boundary_id,
            side: config.side,
            align: config.align,
            side_offset: config.side_offset,
            align_offset: config.align_offset,
            avoid_collisions: config.avoid_collisions,
            collision_padding: config.collision_padding,
            arrow_padding: config.arrow_padding,
            hide_when_detached: config.hide_when_detached,
            sticky: config.sticky,
            namespace: config.namespace,
            position_method: config.position_method,
            collision_avoidance: config.collision_avoidance,
            shift_root_boundary: config.shift_root_boundary.clone(),
            limit_shift: config.limit_shift,
            adaptive_origin: config.adaptive_origin,
            emit_unprefixed_vars: config.emit_unprefixed_vars,
            include_arrow_height_in_offset: config.include_arrow_height_in_offset,
        }
    }
}

pub fn compute_overlay_position(config: &OverlayPositionConfig) -> Option<FloatingPlacement> {
    compute_virtual_overlay_position(&VirtualOverlayPositionConfig::from(config))
}

/// Returns the viewport origin `(x, y)` of the innermost transformed ancestor
/// `[data-monoxus-floating-content-wrapper]` containing `content_id`'s wrapper, if any.
///
/// Under CSS Transforms Level 1, any ancestor with `transform != none` establishes the
/// containing block for `position: fixed` descendants. When a nested floating overlay
/// remains a DOM descendant of an outer transformed floating wrapper (for example,
/// non-reparented Native portals or inline portals), subtracting this containing-block
/// origin converts viewport-space coordinates into wrapper-local `translate(x, y)` coords.
fn fixed_containing_wrapper_offset(content_id: &str) -> (f32, f32) {
    let Some(doc) = oxidase::dom::Document::current() else {
        return (0.0, 0.0);
    };
    let Some(el) = doc.element_by_id(content_id) else {
        return (0.0, 0.0);
    };
    let own_wrapper = el.closest("[data-monoxus-floating-content-wrapper]");
    let own_wrapper_id = own_wrapper.as_ref().and_then(|w| w.id());
    let target = own_wrapper.as_ref().unwrap_or(&el);

    let Some(root) = doc
        .query_selector("body")
        .or_else(|| doc.query_selector("html"))
    else {
        return (0.0, 0.0);
    };

    let mut nearest_ancestor_id: Option<String> = None;
    for candidate in root.query_selector_all("[data-monoxus-floating-content-wrapper]") {
        let Some(cand_id) = candidate.id() else {
            continue;
        };
        if own_wrapper_id.as_deref() == Some(cand_id.as_str()) {
            continue;
        }
        if candidate.get_attribute("data-positioning").as_deref() != Some("positioned") {
            continue;
        }
        if candidate.contains(target) {
            nearest_ancestor_id = Some(cand_id);
        }
    }

    if let Some(anc_id) = nearest_ancestor_id
        && let Some(rect) = doc.measure_rect(&anc_id)
    {
        return (rect.x as f32, rect.y as f32);
    }
    (0.0, 0.0)
}

pub fn compute_virtual_overlay_position(
    config: &VirtualOverlayPositionConfig,
) -> Option<FloatingPlacement> {
    use oxidase_floating_ui::geometry::{
        ClientRectObject, DefaultVirtualElement, ElementOrVirtual, Rect as FloatingRect,
    };
    use oxidase_floating_ui::platform::FloatingPlatform;
    use std::rc::Rc;

    let platform = oxidase::floating::HostFloatingPlatform::current()?;
    let content_str = config.content_id.to_string();

    let direction = if platform.is_rtl(&content_str) {
        Direction::Rtl
    } else {
        Direction::Ltr
    };
    let physical_requested_side = config.side.resolve_physical(direction);

    let placement = match (physical_requested_side, config.align) {
        (PlacementSide::Top, PlacementAlign::Start) => {
            oxidase_floating_ui::geometry::Placement::TopStart
        }
        (PlacementSide::Top, PlacementAlign::Center) => {
            oxidase_floating_ui::geometry::Placement::Top
        }
        (PlacementSide::Top, PlacementAlign::End) => {
            oxidase_floating_ui::geometry::Placement::TopEnd
        }
        (PlacementSide::Right, PlacementAlign::Start) => {
            oxidase_floating_ui::geometry::Placement::RightStart
        }
        (PlacementSide::Right, PlacementAlign::Center) => {
            oxidase_floating_ui::geometry::Placement::Right
        }
        (PlacementSide::Right, PlacementAlign::End) => {
            oxidase_floating_ui::geometry::Placement::RightEnd
        }
        (PlacementSide::Bottom, PlacementAlign::Start) => {
            oxidase_floating_ui::geometry::Placement::BottomStart
        }
        (PlacementSide::Bottom, PlacementAlign::Center) => {
            oxidase_floating_ui::geometry::Placement::Bottom
        }
        (PlacementSide::Bottom, PlacementAlign::End) => {
            oxidase_floating_ui::geometry::Placement::BottomEnd
        }
        (PlacementSide::Left, PlacementAlign::Start) => {
            oxidase_floating_ui::geometry::Placement::LeftStart
        }
        (PlacementSide::Left, PlacementAlign::Center) => {
            oxidase_floating_ui::geometry::Placement::Left
        }
        (PlacementSide::Left, PlacementAlign::End) => {
            oxidase_floating_ui::geometry::Placement::LeftEnd
        }
        (PlacementSide::InlineStart | PlacementSide::InlineEnd, _) => unreachable!(),
    };

    let mut middlewares: Vec<Box<dyn oxidase_floating_ui::types::Middleware<String, ()>>> =
        Vec::new();

    let arrow_dims = config
        .arrow_id
        .and_then(|aid| platform.get_dimensions(aid).ok());
    let arrow_width = arrow_dims
        .as_ref()
        .map(|dims| dims.width)
        .filter(|w| w.is_finite() && *w > 0.0)
        .unwrap_or(0.0);
    let arrow_height = arrow_dims
        .as_ref()
        .map(|dims| dims.height)
        .filter(|h| h.is_finite() && *h > 0.0)
        .unwrap_or(0.0);

    let main_axis_offset = config.side_offset as f64
        + if config.include_arrow_height_in_offset {
            arrow_height
        } else {
            0.0
        };
    middlewares.push(Box::new(oxidase_floating_ui::middleware::Offset::new(
        oxidase_floating_ui::middleware::OffsetOptions::Values(
            oxidase_floating_ui::middleware::OffsetOptionsValues::default()
                .main_axis(main_axis_offset)
                .alignment_axis(config.align_offset as f64),
        ),
    )));

    let padding = config.collision_padding.max(0.0);
    let mut base_overflow_opts =
        oxidase_floating_ui::detect_overflow::DetectOverflowOptions::default()
            .padding(oxidase_floating_ui::geometry::Padding::All(padding as f64));
    if let Some(bid) = config.boundary_id {
        base_overflow_opts =
            base_overflow_opts.boundary(oxidase_floating_ui::types::Boundary::Element(
                bid.to_string(),
            ));
    } else {
        base_overflow_opts =
            base_overflow_opts.boundary(oxidase_floating_ui::types::Boundary::ClippingAncestors);
    }

    if config.avoid_collisions {
        let mut shift_overflow_opts = base_overflow_opts.clone();
        if let Some(ref rb) = config.shift_root_boundary {
            shift_overflow_opts = shift_overflow_opts.root_boundary(rb.clone());
        }

        if let Some(ca) = config.collision_avoidance {
            let flip_mw: Option<Box<dyn oxidase_floating_ui::types::Middleware<String, ()>>> =
                if ca.side == FloatingCollisionAvoidanceMode::None {
                    None
                } else {
                    let mut flip_opts = oxidase_floating_ui::middleware::FlipOptions::default()
                        .detect_overflow(base_overflow_opts.clone())
                        .main_axis(ca.side == FloatingCollisionAvoidanceMode::Flip)
                        .cross_axis(if ca.align == FloatingCollisionAvoidanceMode::Flip {
                            oxidase_floating_ui::middleware::CrossAxis::Alignment
                        } else {
                            oxidase_floating_ui::middleware::CrossAxis::False
                        });
                    match ca.fallback_axis_side {
                        FloatingFallbackAxisSide::None => {}
                        FloatingFallbackAxisSide::Start => {
                            flip_opts = flip_opts.fallback_axis_side_direction(
                                oxidase_floating_ui::geometry::Alignment::Start,
                            );
                        }
                        FloatingFallbackAxisSide::End => {
                            flip_opts = flip_opts.fallback_axis_side_direction(
                                oxidase_floating_ui::geometry::Alignment::End,
                            );
                        }
                    }
                    Some(Box::new(oxidase_floating_ui::middleware::Flip::new(
                        flip_opts,
                    )))
                };

            let shift_disabled = ca.align == FloatingCollisionAvoidanceMode::None
                && ca.side != FloatingCollisionAvoidanceMode::Shift;
            let shift_mw: Option<Box<dyn oxidase_floating_ui::types::Middleware<String, ()>>> =
                if shift_disabled {
                    None
                } else {
                    let cross_axis_shift =
                        config.sticky || ca.side == FloatingCollisionAvoidanceMode::Shift;
                    let mut shift_opts = oxidase_floating_ui::middleware::ShiftOptions::default()
                        .detect_overflow(shift_overflow_opts)
                        .main_axis(ca.align != FloatingCollisionAvoidanceMode::None)
                        .cross_axis(cross_axis_shift);
                    if config.limit_shift && !config.sticky {
                        shift_opts =
                            shift_opts.limiter(oxidase_floating_ui::middleware::limit_shift(
                                oxidase_floating_ui::middleware::LimitShiftOptions::default()
                                    .main_axis(true)
                                    .cross_axis(cross_axis_shift),
                            ));
                    }
                    Some(Box::new(oxidase_floating_ui::middleware::Shift::new(
                        shift_opts,
                    )))
                };

            let shift_first = ca.side == FloatingCollisionAvoidanceMode::Shift
                || ca.align == FloatingCollisionAvoidanceMode::Shift
                || config.align == PlacementAlign::Center;
            if shift_first {
                if let Some(mw) = shift_mw {
                    middlewares.push(mw);
                }
                if let Some(mw) = flip_mw {
                    middlewares.push(mw);
                }
            } else {
                if let Some(mw) = flip_mw {
                    middlewares.push(mw);
                }
                if let Some(mw) = shift_mw {
                    middlewares.push(mw);
                }
            }
        } else {
            middlewares.push(Box::new(oxidase_floating_ui::middleware::Flip::new(
                oxidase_floating_ui::middleware::FlipOptions::default()
                    .detect_overflow(base_overflow_opts.clone()),
            )));

            let mut shift_opts = oxidase_floating_ui::middleware::ShiftOptions::default()
                .detect_overflow(shift_overflow_opts)
                .main_axis(true)
                .cross_axis(false);
            if config.limit_shift && !config.sticky {
                shift_opts = shift_opts.limiter(oxidase_floating_ui::middleware::limit_shift(
                    oxidase_floating_ui::middleware::LimitShiftOptions::default()
                        .main_axis(true)
                        .cross_axis(false),
                ));
            }
            middlewares.push(Box::new(oxidase_floating_ui::middleware::Shift::new(
                shift_opts,
            )));
        }
    }

    let use_size_middleware =
        config.emit_unprefixed_vars || config.adaptive_origin || config.collision_avoidance.is_some();
    if use_size_middleware {
        middlewares.push(Box::new(oxidase_floating_ui::middleware::Size::new(
            oxidase_floating_ui::middleware::SizeOptions::new()
                .detect_overflow(base_overflow_opts)
                .apply(&capture_size_apply),
        )));
    }

    if let Some(aid) = config.arrow_id {
        middlewares.push(Box::new(oxidase_floating_ui::middleware::Arrow::new(
            oxidase_floating_ui::middleware::ArrowOptions::new(aid.to_string()).padding(
                oxidase_floating_ui::geometry::Padding::All(config.arrow_padding as f64),
            ),
        )));
    }

    // `oxidase-floating-ui v0.4.7+` resolves `VirtualPoint` + `Hide` safely even when `context_element_id` is `None`.
    if config.hide_when_detached {
        let mut hide_overflow =
            oxidase_floating_ui::detect_overflow::DetectOverflowOptions::default();
        if let Some(bid) = config.boundary_id {
            hide_overflow = hide_overflow
                .boundary(oxidase_floating_ui::types::Boundary::Element(
                    bid.to_string(),
                ))
                .padding(oxidase_floating_ui::geometry::Padding::All(
                    config.collision_padding as f64,
                ));
        } else {
            hide_overflow = hide_overflow
                .boundary(oxidase_floating_ui::types::Boundary::ClippingAncestors)
                .padding(oxidase_floating_ui::geometry::Padding::All(0.0));
        }
        middlewares.push(Box::new(oxidase_floating_ui::middleware::Hide::new(
            oxidase_floating_ui::middleware::HideOptions::default().detect_overflow(hide_overflow),
        )));
    }

    let (anchor_rect, content_size, anchor_id_owned) = match config.anchor {
        OverlayAnchor::Element(anchor_id) => {
            let anchor_str = anchor_id.to_string();
            let element_rects = platform.get_element_rects(&anchor_str, &content_str).ok()?;
            (
                Rect::new(
                    element_rects.reference.x as f32,
                    element_rects.reference.y as f32,
                    element_rects.reference.width as f32,
                    element_rects.reference.height as f32,
                ),
                Size::new(
                    element_rects.floating.width as f32,
                    element_rects.floating.height as f32,
                ),
                Some(anchor_str),
            )
        }
        OverlayAnchor::VirtualPoint {
            x,
            y,
            width,
            height,
            ..
        } => {
            let dims = platform.get_dimensions(&content_str).ok()?;
            (
                Rect::new(x, y, width, height),
                Size::new(dims.width as f32, dims.height as f32),
                None,
            )
        }
    };

    let boundary = if let Some(bid) = config.boundary_id {
        oxidase_floating_ui::types::Boundary::Element(bid.to_string())
    } else {
        oxidase_floating_ui::types::Boundary::ClippingAncestors
    };
    let clip_rect = platform
        .get_clipping_rect(&content_str, boundary)
        .unwrap_or_default();

    let strategy = match config.position_method {
        FloatingPositionMethod::Absolute => oxidase_floating_ui::geometry::Strategy::Absolute,
        FloatingPositionMethod::Fixed => oxidase_floating_ui::geometry::Strategy::Fixed,
    };

    let compute_config = oxidase_floating_ui::types::ComputePositionConfig::new(&platform)
        .placement(placement)
        .strategy(strategy)
        .middleware(middlewares);
    let reference = match (&anchor_id_owned, config.anchor) {
        (Some(anchor_str), _) => ElementOrVirtual::Element(anchor_str),
        (
            None,
            OverlayAnchor::VirtualPoint {
                x,
                y,
                width,
                height,
                context_element_id,
            },
        ) => {
            let virtual_rect = FloatingRect::new(x as f64, y as f64, width as f64, height as f64);
            let mut virtual_el =
                DefaultVirtualElement::new(Rc::new(move || ClientRectObject::from(virtual_rect)));
            if let Some(ctx_id) = context_element_id {
                virtual_el = virtual_el.context_element(ctx_id.to_string());
            }
            ElementOrVirtual::VirtualElement(Box::new(virtual_el))
        }
        (None, OverlayAnchor::Element(_)) => unreachable!(),
    };
    LAST_SIZE_AVAILABLE.with(|cell| cell.set(None));
    let result = oxidase_floating_ui::compute_position(reference, &content_str, compute_config);
    let size_middleware_avail = LAST_SIZE_AVAILABLE.with(|cell| cell.take());

    let (side, align) = match result.placement {
        oxidase_floating_ui::geometry::Placement::Top => {
            (PlacementSide::Top, PlacementAlign::Center)
        }
        oxidase_floating_ui::geometry::Placement::TopStart => {
            (PlacementSide::Top, PlacementAlign::Start)
        }
        oxidase_floating_ui::geometry::Placement::TopEnd => {
            (PlacementSide::Top, PlacementAlign::End)
        }
        oxidase_floating_ui::geometry::Placement::Right => {
            (PlacementSide::Right, PlacementAlign::Center)
        }
        oxidase_floating_ui::geometry::Placement::RightStart => {
            (PlacementSide::Right, PlacementAlign::Start)
        }
        oxidase_floating_ui::geometry::Placement::RightEnd => {
            (PlacementSide::Right, PlacementAlign::End)
        }
        oxidase_floating_ui::geometry::Placement::Bottom => {
            (PlacementSide::Bottom, PlacementAlign::Center)
        }
        oxidase_floating_ui::geometry::Placement::BottomStart => {
            (PlacementSide::Bottom, PlacementAlign::Start)
        }
        oxidase_floating_ui::geometry::Placement::BottomEnd => {
            (PlacementSide::Bottom, PlacementAlign::End)
        }
        oxidase_floating_ui::geometry::Placement::Left => {
            (PlacementSide::Left, PlacementAlign::Center)
        }
        oxidase_floating_ui::geometry::Placement::LeftStart => {
            (PlacementSide::Left, PlacementAlign::Start)
        }
        oxidase_floating_ui::geometry::Placement::LeftEnd => {
            (PlacementSide::Left, PlacementAlign::End)
        }
    };

    let x = result.x as f32;
    let y = result.y as f32;

    let available_size = if let Some((avail_w, avail_h)) = size_middleware_avail {
        Size::new(avail_w, avail_h)
    } else if clip_rect.width > 0.0 && clip_rect.height > 0.0 {
        let is_y_axis = matches!(side, PlacementSide::Top | PlacementSide::Bottom);
        let floating_rect = Rect::new(x, y, content_size.width(), content_size.height());
        let boundary_rect = Rect::new(
            clip_rect.x as f32,
            clip_rect.y as f32,
            clip_rect.width as f32,
            clip_rect.height as f32,
        );
        ui_sdk::foundation::overlay::compute_available_size(
            side,
            align,
            direction,
            floating_rect,
            boundary_rect,
            config.collision_padding,
            config.avoid_collisions && is_y_axis,
            config.avoid_collisions && !is_y_axis,
        )
    } else {
        Size::new(clip_rect.width as f32, clip_rect.height as f32)
    };
    let resolved_inline_align = resolve_inline_align(align, direction);

    let transform_origin_x = match side {
        PlacementSide::Right => 0.0,
        PlacementSide::Left => content_size.width(),
        PlacementSide::Top | PlacementSide::Bottom => clamp_to_extent(
            aligned_horizontal_point(anchor_rect, resolved_inline_align) - x,
            content_size.width(),
        ),
        PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
    };
    let transform_origin_y = match side {
        PlacementSide::Bottom => 0.0,
        PlacementSide::Top => content_size.height(),
        PlacementSide::Left | PlacementSide::Right => clamp_to_extent(
            aligned_vertical_point(anchor_rect, align) - y,
            content_size.height(),
        ),
        PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
    };

    let hide_data: Option<oxidase_floating_ui::middleware::HideData> = result
        .middleware_data
        .get_as(oxidase_floating_ui::middleware::HIDE_NAME);
    let reference_hidden = if config.sticky {
        false
    } else {
        hide_data.and_then(|h| h.reference_hidden).unwrap_or(false)
    };

    let arrow_data: Option<oxidase_floating_ui::middleware::ArrowData> = result
        .middleware_data
        .get_as(oxidase_floating_ui::middleware::ARROW_NAME);
    let shift_data: Option<oxidase_floating_ui::middleware::ShiftData> = result
        .middleware_data
        .get_as(oxidase_floating_ui::middleware::SHIFT_NAME);

    let is_vertical = matches!(side, PlacementSide::Top | PlacementSide::Bottom);
    let has_arrow = config.arrow_id.is_some();
    let arrow_offset = if is_vertical {
        arrow_data
            .as_ref()
            .and_then(|d| d.x)
            .map(|v| v as f32)
            .or_else(|| {
                (!has_arrow).then(|| clamp_to_extent(anchor_rect.center_x() - x, content_size.width()))
            })
    } else {
        arrow_data
            .as_ref()
            .and_then(|d| d.y)
            .map(|v| v as f32)
            .or_else(|| {
                (!has_arrow).then(|| clamp_to_extent(anchor_rect.center_y() - y, content_size.height()))
            })
    };
    let arrow_axis_size = if has_arrow {
        if is_vertical {
            arrow_width as f32
        } else {
            arrow_height as f32
        }
    } else {
        0.0
    };
    let shift_x = shift_data.as_ref().map(|d| d.x as f32).unwrap_or(0.0);
    let shift_y = shift_data.as_ref().map(|d| d.y as f32).unwrap_or(0.0);
    let cross_axis_shift_enabled = shift_data.as_ref().is_some_and(|d| {
        if is_vertical {
            d.enabled.y
        } else {
            d.enabled.x
        }
    });
    let transform_origin_css = compute_floating_transform_origin(
        side,
        align,
        direction,
        config.side_offset,
        shift_x,
        shift_y,
        cross_axis_shift_enabled,
        has_arrow,
        arrow_offset,
        arrow_axis_size,
        anchor_rect.center_y() - y,
    );

    let (cb_x, cb_y) = if config.position_method == FloatingPositionMethod::Fixed {
        fixed_containing_wrapper_offset(&content_str)
    } else {
        (0.0, 0.0)
    };
    let adj_x = x - cb_x;
    let adj_y = y - cb_y;

    let ns = config.namespace.unwrap_or(GeometryVars::DEFAULT_NAMESPACE);
    let geometry = GeometryVars::new(
        ns.to_string(),
        adj_x,
        adj_y,
        transform_origin_x,
        transform_origin_y,
        available_size.width(),
        available_size.height(),
        anchor_rect.width(),
        anchor_rect.height(),
        content_size.width(),
        content_size.height(),
    )
    .with_css_prefix("monoxus")
    .with_transform_origin_css(transform_origin_css);

    let arrow = if reference_hidden {
        FloatingArrowPosition::new(None, None, true)
    } else if let Some(data) = arrow_data {
        let arrow_x = data.x.map(|v| v as f32);
        let arrow_y = data.y.map(|v| v as f32);
        let hidden = arrow_x.is_none() && arrow_y.is_none();
        FloatingArrowPosition::new(arrow_x, arrow_y, hidden)
            .with_uncentered(data.center_offset.abs() > 1e-3)
    } else {
        arrow_position(side, anchor_rect, content_size, x, y, config.arrow_padding)
    };

    let mut placed = FloatingPlacement::new(side, align, geometry, arrow, reference_hidden)
        .with_position_method(config.position_method);

    if config.adaptive_origin {
        let container_size = {
            use oxidase_floating_ui::types::{
                Boundary as FloatingBoundary, GetClippingRectArgs, Platform as FloatingCorePlatform,
                RootBoundary as FloatingRootBoundary,
            };
            let offset_parent = FloatingCorePlatform::get_offset_parent(&platform, &content_str);
            match (config.position_method, offset_parent) {
                (
                    FloatingPositionMethod::Absolute,
                    Some(oxidase_floating_ui::geometry::OwnedElementOrWindow::Element(parent_id)),
                ) => {
                    let dims = FloatingCorePlatform::get_dimensions(&platform, &parent_id);
                    Size::new(dims.width as f32, dims.height as f32)
                }
                _ => {
                    let vp = FloatingCorePlatform::get_clipping_rect(
                        &platform,
                        GetClippingRectArgs {
                            element: &content_str,
                            boundary: FloatingBoundary::RootViewport,
                            root_boundary: FloatingRootBoundary::LayoutViewport,
                            strategy,
                        },
                    );
                    Size::new(vp.width as f32, vp.height as f32)
                }
            }
        };
        let (style_mode, inset_x, inset_y) = compute_adaptive_origin_inset(
            side,
            direction,
            adj_x,
            adj_y,
            content_size,
            container_size,
        );
        placed = placed
            .with_style_mode(style_mode)
            .with_inset_coords(inset_x, inset_y);
    }

    Some(placed)
}

/// Scroll reaction policy for [`use_floating_layer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FloatingScrollPolicy {
    /// Reposition continuously on ancestor scroll (Popover, Select, Combobox, Menu, HoverCard).
    #[default]
    Reposition,
    /// Close on scroll unless a 1-frame focus-scroll guard is armed (Tooltip `FM-OVL-7`).
    CloseOnScrollUnlessGuarded,
}

/// Owned specification passed to [`use_floating_layer`] driving live sync, 1-frame, and async
/// placement measurement plus z-index hoisting and auto-update monitoring.
#[derive(Clone, Debug, PartialEq)]
pub struct FloatingMonitorSpec {
    pub anchor_id: String,
    pub virtual_anchor: Option<(f32, f32, f32, f32, Option<String>)>,
    pub content_id: String,
    pub measurement_id: Option<String>,
    pub arrow_id: Option<String>,
    pub boundary_id: Option<String>,
    pub side: PlacementSide,
    pub align: PlacementAlign,
    pub direction: Direction,
    pub side_offset: f32,
    pub align_offset: f32,
    pub avoid_collisions: bool,
    pub collision_padding: f32,
    pub arrow_padding: f32,
    pub hide_when_detached: bool,
    pub sticky: bool,
    pub namespace: Option<String>,
    pub scroll_policy: FloatingScrollPolicy,
    pub position_method: FloatingPositionMethod,
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    pub shift_root_boundary: Option<RootBoundary>,
    pub limit_shift: bool,
    pub adaptive_origin: bool,
    pub emit_unprefixed_vars: bool,
    pub include_arrow_height_in_offset: bool,
}

impl FloatingMonitorSpec {
    pub fn new(anchor_id: impl Into<String>, content_id: impl Into<String>) -> Self {
        Self {
            anchor_id: anchor_id.into(),
            virtual_anchor: None,
            content_id: content_id.into(),
            measurement_id: None,
            arrow_id: None,
            boundary_id: None,
            side: PlacementSide::Bottom,
            align: PlacementAlign::Center,
            direction: Direction::Ltr,
            side_offset: 0.0,
            align_offset: 0.0,
            avoid_collisions: true,
            collision_padding: 0.0,
            arrow_padding: 0.0,
            hide_when_detached: false,
            sticky: false,
            namespace: None,
            scroll_policy: FloatingScrollPolicy::Reposition,
            position_method: FloatingPositionMethod::Fixed,
            collision_avoidance: None,
            shift_root_boundary: None,
            limit_shift: true,
            adaptive_origin: false,
            emit_unprefixed_vars: false,
            include_arrow_height_in_offset: true,
        }
    }

    pub fn effective_measurement_id(&self) -> &str {
        self.measurement_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .unwrap_or(self.content_id.as_str())
    }
}

/// Zero-overhead `Copy` handle returned by [`use_floating_layer`] encapsulating live placement,
/// readiness, z-index hoisting (with `computed_z_index_for_element` fallback), `arrow_id`
/// registration (`B11`), focus-scroll guard (`FM-OVL-7`), and async `MountedHandle` fallback.
#[derive(Clone, Copy, PartialEq)]
pub struct FloatingHandle {
    placement: Signal<Option<FloatingPlacement>>,
    readiness: Signal<FloatingReadiness>,
    content_z_index: Signal<Option<String>>,
    anchor_handle: Signal<Option<MountedHandle>>,
    content_handle: Signal<Option<MountedHandle>>,
    arrow_id: Signal<Option<String>>,
    focus_scroll_guard: CopyValue<bool>,
    watcher: WatcherSlot,
    spec: CopyValue<FloatingMonitorSpec>,
    on_scroll_close: CopyValue<Option<EventHandler<()>>>,
    alive: CopyValue<bool>,
}

impl FloatingHandle {
    pub fn placement(&self) -> Option<FloatingPlacement> {
        self.placement.cloned()
    }

    pub fn readiness(&self) -> FloatingReadiness {
        *self.readiness.read()
    }

    pub fn content_z_index(&self) -> Option<String> {
        self.content_z_index.cloned()
    }

    pub fn wrapper_style(&self) -> String {
        let z_index = self.content_z_index.read();
        let adaptive = self.spec.try_read().is_ok_and(|s| s.adaptive_origin);
        match self.placement() {
            Some(ref placement) => placement.wrapper_style(self.readiness(), z_index.as_deref()),
            None if adaptive => {
                FloatingReadiness::wrapper_measuring_style_adaptive(z_index.as_deref())
            }
            None => FloatingReadiness::wrapper_measuring_style(z_index.as_deref()),
        }
    }

    /// Serializes `--monoxus-<ns>-*` variables (plus optional Radix compatibility aliases
    /// and unprefixed `--available-*`/`--anchor-*`/`--transform-origin` vars when
    /// `spec.emit_unprefixed_vars` is enabled) via
    /// `ui_sdk::foundation::overlay::floating::serialize_css_custom_properties`.
    pub fn css_custom_properties(&self, compat_alias: Option<(&str, &str)>) -> String {
        let emit_unprefixed = self
            .spec
            .try_read()
            .is_ok_and(|s| s.emit_unprefixed_vars);
        let Some(placement) = self.placement() else {
            return if emit_unprefixed {
                GeometryVars::unprefixed_seeded_css_custom_properties().to_string()
            } else {
                String::new()
            };
        };
        let geom = placement.geometry();
        let mut vars: Vec<(String, String)> = match compat_alias {
            Some((prefix, anchor_label)) => geom
                .css_iter()
                .chain(geom.compatibility_alias_iter(prefix, anchor_label))
                .collect(),
            None => geom.css_iter().collect(),
        };
        if emit_unprefixed {
            vars.extend(geom.unprefixed_css_iter());
        }
        serialize_css_custom_properties(&vars)
    }

    /// Serializes unprefixed floating CSS custom properties (`--available-width`,
    /// `--available-height`, `--anchor-width`, `--anchor-height`, `--transform-origin`),
    /// seeded to `100vw`/`100vh` prior to first measurement.
    pub fn unprefixed_css_custom_properties(&self) -> String {
        format_unprefixed_floating_css_vars(self.placement().as_ref().map(|p| p.geometry()))
    }

    pub fn arrow_id(&self) -> Option<String> {
        self.arrow_id.cloned()
    }

    pub fn register_arrow_id(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut sig = self.arrow_id;
        sync_signal(&mut sig, Some(id));
    }

    pub fn unregister_arrow_id(&self, id: &str) {
        let mut sig = self.arrow_id;
        if sig.try_peek().is_ok_and(|cur| cur.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn capture_anchor(&self, handle: MountedHandle) {
        let mut sig = self.anchor_handle;
        if let Ok(mut w) = sig.try_write() {
            *w = Some(handle);
        }
        self.refresh();
    }

    pub fn capture_content(&self, handle: MountedHandle) {
        let mut sig = self.content_handle;
        if let Ok(mut w) = sig.try_write() {
            *w = Some(handle);
        }
        self.sync_z_index();
        self.refresh();
    }

    /// Arms a 1-frame scroll-close guard so focus-triggered scrolls reposition rather than close (`FM-OVL-7`).
    pub fn arm_focus_scroll_guard(&self) {
        let mut guard = self.focus_scroll_guard;
        if let Ok(mut w) = guard.try_write() {
            *w = true;
        }
        let alive = self.alive;
        spawn_root_task(async move {
            let _ = oxidase::frame::next_frame().await;
            if alive.try_read().is_ok_and(|a| *a)
                && let Ok(mut w) = guard.try_write()
            {
                *w = false;
            }
        });
    }

    pub fn sync_z_index(&self) {
        let Ok(spec) = self.spec.try_read() else {
            return;
        };
        let measurement_id = spec.effective_measurement_id().to_owned();
        let content_id = spec.content_id.clone();
        drop(spec);

        let next =
            normalize_hoisted_z_index(get_element_computed_z_index(&measurement_id).as_deref())
                .or_else(|| {
                    (content_id != measurement_id)
                        .then(|| {
                            normalize_hoisted_z_index(
                                get_element_computed_z_index(&content_id).as_deref(),
                            )
                        })
                        .flatten()
                })
                .or_else(|| {
                    let handle = self
                        .content_handle
                        .try_peek()
                        .ok()
                        .and_then(|h| h.clone())?;
                    let el = oxidase::Element::from_mounted(handle);
                    normalize_hoisted_z_index(computed_z_index_for_element(&el).as_deref())
                });

        let mut sig = self.content_z_index;
        sync_signal(&mut sig, next);
    }

    pub fn clear_z_index(&self) {
        let mut sig = self.content_z_index;
        sync_signal(&mut sig, None);
    }

    /// Computes live placement synchronously via `compute_virtual_overlay_position`.
    /// Returns `true` when positive content dimensions were measured and placement is ready.
    pub fn recalculate_sync(&self) -> bool {
        let Ok(spec) = self.spec.try_read().map(|g| g.clone()) else {
            return false;
        };
        let registered_arrow = self.arrow_id.try_peek().ok().and_then(|a| a.clone());
        let effective_arrow = registered_arrow.or_else(|| spec.arrow_id.clone());

        let anchor = match &spec.virtual_anchor {
            Some((x, y, width, height, ctx_id)) => OverlayAnchor::VirtualPoint {
                x: *x,
                y: *y,
                width: *width,
                height: *height,
                context_element_id: ctx_id.as_deref(),
            },
            None => OverlayAnchor::Element(spec.anchor_id.as_str()),
        };

        let config = VirtualOverlayPositionConfig {
            anchor,
            content_id: spec.effective_measurement_id(),
            arrow_id: effective_arrow.as_deref(),
            boundary_id: spec.boundary_id.as_deref(),
            side: spec.side,
            align: spec.align,
            side_offset: spec.side_offset,
            align_offset: spec.align_offset,
            avoid_collisions: spec.avoid_collisions,
            collision_padding: spec.collision_padding,
            arrow_padding: spec.arrow_padding,
            hide_when_detached: spec.hide_when_detached,
            sticky: spec.sticky,
            namespace: spec.namespace.as_deref(),
            position_method: spec.position_method,
            collision_avoidance: spec.collision_avoidance,
            shift_root_boundary: spec.shift_root_boundary.clone(),
            limit_shift: spec.limit_shift,
            adaptive_origin: spec.adaptive_origin,
            emit_unprefixed_vars: spec.emit_unprefixed_vars,
            include_arrow_height_in_offset: spec.include_arrow_height_in_offset,
        };

        self.sync_z_index();

        let Some(computed) = compute_virtual_overlay_position(&config) else {
            return false;
        };

        let geom = computed.geometry();
        let has_positive_size = geom.content_width() > 0.0 && geom.content_height() > 0.0;
        if !has_positive_size
            && self
                .readiness
                .try_peek()
                .is_ok_and(|r| *r == FloatingReadiness::Ready)
        {
            return true;
        }
        let next_readiness = if has_positive_size {
            FloatingReadiness::Ready
        } else {
            FloatingReadiness::Measuring
        };
        let is_ready = next_readiness == FloatingReadiness::Ready;

        let mut readiness_sig = self.readiness;
        sync_signal(&mut readiness_sig, next_readiness);

        let mut placement_sig = self.placement;
        sync_signal(&mut placement_sig, Some(computed));

        is_ready
    }

    /// Runs [`Self::recalculate_sync`] and falls back to async `MountedHandle::get_client_rect`
    /// measurement when synchronous DOM measurement is unavailable.
    pub async fn recalculate_with_async_fallback(&self) {
        if self.recalculate_sync() {
            return;
        }
        let anchor_h = self.anchor_handle.try_peek().ok().and_then(|h| h.clone());
        let content_h = self.content_handle.try_peek().ok().and_then(|h| h.clone());
        let (Some(ah), Some(ch)) = (anchor_h, content_h) else {
            return;
        };
        let (Ok(anchor_rect), Ok(content_rect)) =
            (ah.get_client_rect().await, ch.get_client_rect().await)
        else {
            return;
        };
        if !self.alive.try_read().is_ok_and(|a| *a) {
            return;
        }
        let Ok(spec) = self.spec.try_read().map(|g| g.clone()) else {
            return;
        };

        let anchor = Rect::new(
            anchor_rect.origin.x as f32,
            anchor_rect.origin.y as f32,
            anchor_rect.width() as f32,
            anchor_rect.height() as f32,
        );
        let content_size = Size::new(content_rect.width() as f32, content_rect.height() as f32);
        let avail_size = get_viewport_size()
            .await
            .ok()
            .map(|vp| Size::new(vp[0] as f32, vp[1] as f32));

        let mut layer = FloatingLayer::new(spec.side)
            .with_css_prefix("monoxus")
            .with_align(spec.align)
            .with_direction(spec.direction)
            .with_side_offset(spec.side_offset)
            .with_align_offset(spec.align_offset)
            .with_avoid_collisions(spec.avoid_collisions)
            .with_collision_padding(spec.collision_padding)
            .with_arrow_padding(spec.arrow_padding)
            .with_sticky(if spec.sticky {
                StickyStrategy::Always
            } else {
                StickyStrategy::Partial
            })
            .with_hide_when_detached(spec.hide_when_detached);
        if let Some(ns) = spec.namespace {
            layer = layer.with_namespace(ns);
        }

        let placement = match avail_size {
            Some(avail) => layer
                .with_available_space(avail)
                .position_with_available_size(anchor, content_size, avail),
            None => layer.position(anchor, content_size),
        };

        self.sync_z_index();

        let geom = placement.geometry();
        let has_positive_size = geom.content_width() > 0.0 && geom.content_height() > 0.0;
        if !has_positive_size
            && self
                .readiness
                .try_peek()
                .is_ok_and(|r| *r == FloatingReadiness::Ready)
        {
            return;
        }
        let next_readiness = if has_positive_size {
            FloatingReadiness::Ready
        } else {
            FloatingReadiness::Measuring
        };
        let mut readiness_sig = self.readiness;
        sync_signal(&mut readiness_sig, next_readiness);

        let mut placement_sig = self.placement;
        sync_signal(&mut placement_sig, Some(placement));
    }

    /// Triggers an immediate sync placement pass plus a 1-frame deferred measurement pass.
    pub fn refresh(&self) {
        let _ = self.recalculate_sync();
        let handle = *self;
        let expected_gen = self.watcher.generation();
        spawn_root_task(async move {
            let _ = oxidase::frame::next_frame().await;
            if handle.alive.try_read().is_ok_and(|a| *a)
                && handle.watcher.generation() == expected_gen
            {
                handle.recalculate_with_async_fallback().await;
            }
        });
    }

    /// Stops live auto-update watching and resets placement, z-index, and readiness state.
    pub fn clear(&self) {
        self.watcher.clear();
        let mut content_h = self.content_handle;
        if content_h.try_peek().is_ok_and(|h| h.is_some())
            && let Ok(mut w) = content_h.try_write()
        {
            *w = None;
        }
        let mut placement_sig = self.placement;
        sync_signal(&mut placement_sig, None);
        self.clear_z_index();
        let mut readiness_sig = self.readiness;
        sync_signal(&mut readiness_sig, FloatingReadiness::Measuring);
    }
}

/// Internal context provided by [`use_floating_layer`] so child portal teleportation hooks
/// can immediately recompute placement after reparenting out of a transformed ancestor wrapper.
#[derive(Clone, Copy)]
pub(crate) struct PortalTeleportRecalcContext(pub(crate) FloatingHandle);

/// Shared zero-overhead floating placement runtime hook unifying sync measurement, 1-frame
/// deferred layout refinement, async `MountedHandle` fallback, z-index hoisting, arrow ID
/// tracking, and scroll policy handling.
pub fn use_floating_layer(
    active: bool,
    spec: FloatingMonitorSpec,
    on_scroll_close: Option<EventHandler<()>>,
) -> FloatingHandle {
    let placement = use_signal(|| None);
    let readiness = use_signal(FloatingReadiness::default);
    let content_z_index = use_signal(|| None);
    let anchor_handle = use_signal(|| None);
    let content_handle = use_signal(|| None);
    let arrow_id = use_signal(|| spec.arrow_id.clone());
    let focus_scroll_guard = use_hook(|| CopyValue::new(false));
    let watcher = use_watcher_slot();
    let mut spec_slot = use_hook(|| CopyValue::new(spec.clone()));
    let mut on_scroll_close_slot = use_hook(|| CopyValue::new(on_scroll_close));
    let mut alive = use_hook(|| CopyValue::new(true));

    spec_slot.set(spec.clone());
    on_scroll_close_slot.set(on_scroll_close);

    let handle = FloatingHandle {
        placement,
        readiness,
        content_z_index,
        anchor_handle,
        content_handle,
        arrow_id,
        focus_scroll_guard,
        watcher,
        spec: spec_slot,
        on_scroll_close: on_scroll_close_slot,
        alive,
    };

    use_context_provider(|| PortalTeleportRecalcContext(handle));

    use_effect(use_reactive(
        (&active, &spec),
        move |(is_active, cur_spec)| {
            let _ = handle.arrow_id.read();
            if !is_active {
                handle.watcher.clear();
                return;
            }

            let anchor_ids: Vec<String> = match &cur_spec.virtual_anchor {
                Some((_, _, _, _, Some(ctx_id))) if !ctx_id.is_empty() => vec![ctx_id.clone()],
                Some(_) => Vec::new(),
                None if !cur_spec.anchor_id.is_empty() => vec![cur_spec.anchor_id.clone()],
                None => Vec::new(),
            };
            let content_id = cur_spec.effective_measurement_id().to_owned();
            let scroll_policy = cur_spec.scroll_policy;

            // Arm the auto-update watcher BEFORE calling `refresh()` so the generation bump
            // inside `arm_with` does not cancel `refresh()`'s deferred `next_frame()` fallback.
            handle.watcher.arm_with(move |expected_gen| {
                let anchor_refs: Vec<&str> = anchor_ids.iter().map(String::as_str).collect();
                start_floating_auto_update_monitor(&anchor_refs, &content_id, move |event| {
                    if !handle.alive.try_read().is_ok_and(|a| *a)
                        || handle.watcher.generation() != expected_gen
                    {
                        return;
                    }
                    match event {
                        FloatingAutoUpdateEvent::Scroll => match scroll_policy {
                            FloatingScrollPolicy::Reposition => {
                                let _ = handle.recalculate_sync();
                            }
                            FloatingScrollPolicy::CloseOnScrollUnlessGuarded => {
                                let guarded = handle
                                    .focus_scroll_guard
                                    .try_read()
                                    .map(|g| *g)
                                    .unwrap_or(false);
                                if guarded {
                                    let _ = handle.recalculate_sync();
                                } else if let Some(cb) =
                                    handle.on_scroll_close.try_read().ok().and_then(|s| *s)
                                {
                                    cb.call(());
                                }
                            }
                        },
                        FloatingAutoUpdateEvent::Update => {
                            let _ = handle.recalculate_sync();
                        }
                    }
                })
            });

            handle.refresh();
        },
    ));

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        handle.watcher.clear();
        handle.clear_z_index();
    });

    handle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_overlay_position_returns_none_without_active_platform() {
        let config = VirtualOverlayPositionConfig {
            anchor: OverlayAnchor::VirtualPoint {
                x: 120.0,
                y: 80.0,
                width: 0.0,
                height: 0.0,
                context_element_id: None,
            },
            content_id: "menu-content",
            side: PlacementSide::Bottom,
            align: PlacementAlign::Start,
            side_offset: 4.0,
            avoid_collisions: true,
            collision_padding: 8.0,
            hide_when_detached: true,
            namespace: Some("context-menu"),
            ..VirtualOverlayPositionConfig::new(
                OverlayAnchor::Element(""),
                "menu-content",
            )
        };
        assert_eq!(compute_virtual_overlay_position(&config), None);
    }

    #[cfg(feature = "native")]
    #[test]
    fn native_virtual_overlay_position_supports_hide_with_and_without_context_element() {
        use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
        use oxidase::dom::Document;
        use std::cell::RefCell;
        use std::rc::Rc;

        let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
        let attr = |name: &'static str, val: &str| Attribute {
            name: QualName::new(None, ns!(), LocalName::from(name)),
            value: val.to_string(),
        };

        let mut base_doc_raw = BaseDocument::new(DocumentConfig::default());
        {
            let mut vp = base_doc_raw.viewport_mut();
            vp.window_size = (800, 600);
            vp.hidpi_scale = 1.0;
        }
        let base_doc = Rc::new(RefCell::new(base_doc_raw));
        let doc = Document::from_base(base_doc.clone());

        {
            let mut base = base_doc.borrow_mut();
            let root_id = base.root_node().id;
            let mut mutator = base.mutate();
            let html = mutator.create_element(qname("html"), vec![]);
            let body = mutator
                .create_element(qname("body"), vec![attr("style", "margin: 0; padding: 0;")]);
            let ctx_trigger = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "ctx-trigger"),
                    attr("style", "width: 200px; height: 100px; display: block;"),
                ],
            );
            let content = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "ctx-content"),
                    attr(
                        "style",
                        "position: fixed; width: 120px; height: 80px; display: block;",
                    ),
                ],
            );
            mutator.append_children(body, &[ctx_trigger, content]);
            mutator.append_children(html, &[body]);
            mutator.append_children(root_id, &[html]);
        }
        doc.resolve(0.0);

        Document::with_current(doc, || {
            let with_ctx = compute_virtual_overlay_position(&VirtualOverlayPositionConfig {
                anchor: OverlayAnchor::VirtualPoint {
                    x: 150.0,
                    y: 90.0,
                    width: 0.0,
                    height: 0.0,
                    context_element_id: Some("ctx-trigger"),
                },
                content_id: "ctx-content",
                side: PlacementSide::Bottom,
                align: PlacementAlign::Start,
                side_offset: 6.0,
                avoid_collisions: true,
                collision_padding: 8.0,
                hide_when_detached: true,
                namespace: Some("context-menu"),
                ..VirtualOverlayPositionConfig::new(OverlayAnchor::Element(""), "ctx-content")
            })
            .expect("virtual placement with context_element_id must succeed");

            assert_eq!(with_ctx.side(), PlacementSide::Bottom);
            assert_eq!(with_ctx.align(), PlacementAlign::Start);
            assert!((with_ctx.geometry().x() - 150.0).abs() < 1.0);
            assert!((with_ctx.geometry().y() - 96.0).abs() < 1.0);
            assert!(!with_ctx.reference_hidden());

            let without_ctx = compute_virtual_overlay_position(&VirtualOverlayPositionConfig {
                anchor: OverlayAnchor::VirtualPoint {
                    x: 200.0,
                    y: 120.0,
                    width: 0.0,
                    height: 0.0,
                    context_element_id: None,
                },
                content_id: "ctx-content",
                side: PlacementSide::Right,
                align: PlacementAlign::Start,
                side_offset: 4.0,
                avoid_collisions: true,
                collision_padding: 8.0,
                hide_when_detached: true,
                namespace: Some("context-menu"),
                ..VirtualOverlayPositionConfig::new(OverlayAnchor::Element(""), "ctx-content")
            })
            .expect("virtual placement without context_element_id must not panic");

            assert_eq!(without_ctx.side(), PlacementSide::Right);
            assert!((without_ctx.geometry().x() - 204.0).abs() < 1.0);
            assert!((without_ctx.geometry().y() - 120.0).abs() < 1.0);
            assert!(!without_ctx.reference_hidden());
        });
    }

    #[cfg(feature = "native")]
    #[test]
    fn native_virtual_overlay_position_resolves_rtl_transform_origin_x() {
        use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
        use oxidase::dom::Document;
        use std::cell::RefCell;
        use std::rc::Rc;

        let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
        let attr = |name: &'static str, val: &str| Attribute {
            name: QualName::new(None, ns!(), LocalName::from(name)),
            value: val.to_string(),
        };

        let mut base_doc_raw = BaseDocument::new(DocumentConfig::default());
        {
            let mut vp = base_doc_raw.viewport_mut();
            vp.window_size = (800, 600);
            vp.hidpi_scale = 1.0;
        }
        let base_doc = Rc::new(RefCell::new(base_doc_raw));
        let doc = Document::from_base(base_doc.clone());

        {
            let mut base = base_doc.borrow_mut();
            let root_id = base.root_node().id;
            let mut mutator = base.mutate();
            let html = mutator.create_element(qname("html"), vec![]);
            let body = mutator
                .create_element(qname("body"), vec![attr("style", "margin: 0; padding: 0;")]);
            let anchor = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "rtl-anchor"),
                    attr(
                        "style",
                        "position: fixed; left: 300px; top: 50px; width: 80px; height: 30px; display: block;",
                    ),
                ],
            );
            let content = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "rtl-content"),
                    attr("dir", "rtl"),
                    attr(
                        "style",
                        "direction: rtl; position: fixed; width: 200px; height: 60px; display: block;",
                    ),
                ],
            );
            mutator.append_children(body, &[anchor, content]);
            mutator.append_children(html, &[body]);
            mutator.append_children(root_id, &[html]);
        }
        doc.resolve(0.0);

        Document::with_current(doc, || {
            let start_rtl = compute_overlay_position(&OverlayPositionConfig {
                side: PlacementSide::Bottom,
                align: PlacementAlign::Start,
                side_offset: 4.0,
                avoid_collisions: false,
                namespace: Some("hover-card"),
                ..OverlayPositionConfig::new("rtl-anchor", "rtl-content")
            })
            .expect("RTL BottomStart placement must succeed");

            // Under RTL, Start aligns to anchor right edge (380) => content x=180, transform_origin_x=200.
            assert!(
                (start_rtl.geometry().transform_origin_x() - 200.0).abs() < 1.0,
                "Expected RTL Start transform_origin_x ~ 200.0, got {}",
                start_rtl.geometry().transform_origin_x()
            );

            let end_rtl = compute_overlay_position(&OverlayPositionConfig {
                side: PlacementSide::Bottom,
                align: PlacementAlign::End,
                side_offset: 4.0,
                avoid_collisions: false,
                namespace: Some("hover-card"),
                ..OverlayPositionConfig::new("rtl-anchor", "rtl-content")
            })
            .expect("RTL BottomEnd placement must succeed");

            // Under RTL, End aligns to anchor left edge (300) => content x=300, transform_origin_x=0.
            assert!(
                (end_rtl.geometry().transform_origin_x() - 0.0).abs() < 1.0,
                "Expected RTL End transform_origin_x ~ 0.0, got {}",
                end_rtl.geometry().transform_origin_x()
            );
        });
    }

    #[cfg(feature = "native")]
    #[test]
    fn native_overlay_position_includes_arrow_height_in_offset() {
        use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
        use oxidase::dom::Document;
        use std::cell::RefCell;
        use std::rc::Rc;

        let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
        let attr = |name: &'static str, val: &str| Attribute {
            name: QualName::new(None, ns!(), LocalName::from(name)),
            value: val.to_string(),
        };

        let mut base_doc_raw = BaseDocument::new(DocumentConfig::default());
        {
            let mut vp = base_doc_raw.viewport_mut();
            vp.window_size = (800, 600);
            vp.hidpi_scale = 1.0;
        }
        let base_doc = Rc::new(RefCell::new(base_doc_raw));
        let doc = Document::from_base(base_doc.clone());

        {
            let mut base = base_doc.borrow_mut();
            let root_id = base.root_node().id;
            let mut mutator = base.mutate();
            let html = mutator.create_element(qname("html"), vec![]);
            let body = mutator
                .create_element(qname("body"), vec![attr("style", "margin: 0; padding: 0;")]);
            let anchor = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "arrow-off-anchor"),
                    attr(
                        "style",
                        "position: fixed; left: 200px; top: 200px; width: 80px; height: 30px; display: block;",
                    ),
                ],
            );
            let content = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "arrow-off-content"),
                    attr(
                        "style",
                        "position: fixed; width: 120px; height: 40px; display: block;",
                    ),
                ],
            );
            let arrow = mutator.create_element(
                qname("span"),
                vec![
                    attr("id", "arrow-off-arrow"),
                    attr(
                        "style",
                        "position: absolute; width: 10px; height: 8px; display: block;",
                    ),
                ],
            );
            mutator.append_children(content, &[arrow]);
            mutator.append_children(body, &[anchor, content]);
            mutator.append_children(html, &[body]);
            mutator.append_children(root_id, &[html]);
        }
        doc.resolve(0.0);

        Document::with_current(doc, || {
            let without_arrow = compute_overlay_position(&OverlayPositionConfig {
                side: PlacementSide::Top,
                align: PlacementAlign::Center,
                side_offset: 4.0,
                avoid_collisions: false,
                namespace: Some("tooltip"),
                ..OverlayPositionConfig::new("arrow-off-anchor", "arrow-off-content")
            })
            .expect("placement without arrow must succeed");

            let with_arrow = compute_overlay_position(&OverlayPositionConfig {
                arrow_id: Some("arrow-off-arrow"),
                side: PlacementSide::Top,
                align: PlacementAlign::Center,
                side_offset: 4.0,
                avoid_collisions: false,
                namespace: Some("tooltip"),
                ..OverlayPositionConfig::new("arrow-off-anchor", "arrow-off-content")
            })
            .expect("placement with arrow must succeed");

            // Top side: anchor.top=200, content.height=40, side_offset=4 -> y=156 without arrow;
            // with arrow.height=8 -> y=148 (8px further away from anchor).
            assert!(
                (without_arrow.geometry().y() - with_arrow.geometry().y() - 8.0).abs() < 1.0,
                "Offset middleware must add arrow_height (8px) on mainAxis: without_y={}, with_y={}",
                without_arrow.geometry().y(),
                with_arrow.geometry().y()
            );
        });
    }

    #[cfg(feature = "native")]
    #[test]
    fn native_floating_flip_cross_axis_alignment_and_shift_layout_viewport_with_limit_shift() {
        use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
        use oxidase::dom::Document;
        use std::cell::RefCell;
        use std::rc::Rc;

        let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
        let attr = |name: &'static str, val: &str| Attribute {
            name: QualName::new(None, ns!(), LocalName::from(name)),
            value: val.to_string(),
        };

        // Case 1: 800x600 viewport, anchor near right edge (left=660, width=100, right=760),
        // 600px wide popup with bottom-start overflows right edge -> flips to bottom-end!
        let mut base_doc_raw = BaseDocument::new(DocumentConfig::default());
        {
            let mut vp = base_doc_raw.viewport_mut();
            vp.window_size = (800, 600);
            vp.hidpi_scale = 1.0;
        }
        let base_doc = Rc::new(RefCell::new(base_doc_raw));
        let doc = Document::from_base(base_doc.clone());
        {
            let mut base = base_doc.borrow_mut();
            let root_id = base.root_node().id;
            let mut mutator = base.mutate();
            let html = mutator.create_element(qname("html"), vec![]);
            let body = mutator
                .create_element(qname("body"), vec![attr("style", "margin: 0; padding: 0;")]);
            let anchor_right = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "flip-anchor-right"),
                    attr(
                        "style",
                        "position: fixed; left: 660px; top: 40px; width: 100px; height: 32px; display: block;",
                    ),
                ],
            );
            let anchor_center = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "flip-anchor-center"),
                    attr(
                        "style",
                        "position: fixed; left: 350px; top: 40px; width: 100px; height: 32px; display: block;",
                    ),
                ],
            );
            let popup = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "wide-popup"),
                    attr(
                        "style",
                        "position: fixed; width: 600px; height: 200px; display: block;",
                    ),
                ],
            );
            mutator.append_children(body, &[anchor_right, anchor_center, popup]);
            mutator.append_children(html, &[body]);
            mutator.append_children(root_id, &[html]);
        }
        doc.resolve(0.0);

        Document::with_current(doc, || {
            // Subcase A: bottom-start overflows right edge, bottom-end fits [160..760] -> flips bottom-start -> bottom-end
            let flipped = compute_overlay_position(&OverlayPositionConfig {
                side: PlacementSide::Bottom,
                align: PlacementAlign::Start,
                side_offset: 8.0,
                avoid_collisions: true,
                collision_padding: 5.0,
                collision_avoidance: Some(FloatingCollisionAvoidance::dropdown()),
                shift_root_boundary: Some(RootBoundary::LayoutViewport),
                limit_shift: true,
                adaptive_origin: true,
                emit_unprefixed_vars: true,
                ..OverlayPositionConfig::new("flip-anchor-right", "wide-popup")
            })
            .expect("dropdown flip placement must succeed");

            assert_eq!(flipped.side(), PlacementSide::Bottom);
            assert_eq!(
                flipped.align(),
                PlacementAlign::End,
                "600px popup overflowing right edge must flip bottom-start -> bottom-end"
            );
            let style = FloatingReadiness::Ready.position_style(Some(&flipped));
            assert!(style.contains("left:"));
            assert!(style.contains("top:"));
            assert!(!style.contains("transform: translate"));

            // Subcase B: anchor centered at [350..450] in 800px viewport -> neither bottom-start (350..950)
            // nor bottom-end (-150..450) fits, so popup stays on Bottom (no flip to Left/Right because
            // fallback_axis_side = None) and shifts horizontally inside [5px, 795px].
            let shifted = compute_overlay_position(&OverlayPositionConfig {
                side: PlacementSide::Bottom,
                align: PlacementAlign::Start,
                side_offset: 8.0,
                avoid_collisions: true,
                collision_padding: 5.0,
                collision_avoidance: Some(FloatingCollisionAvoidance::dropdown()),
                shift_root_boundary: Some(RootBoundary::LayoutViewport),
                limit_shift: true,
                adaptive_origin: true,
                emit_unprefixed_vars: true,
                ..OverlayPositionConfig::new("flip-anchor-center", "wide-popup")
            })
            .expect("dropdown shift placement must succeed");

            assert_eq!(
                shifted.side(),
                PlacementSide::Bottom,
                "fallback_axis_side=None must prevent flipping to Left/Right"
            );
            let geom = shifted.geometry();
            assert!(
                geom.x() >= 5.0 && geom.x() + geom.content_width() <= 795.0,
                "shifted 600px popup must fit within [5px, 795px], got x={} right={}",
                geom.x(),
                geom.x() + geom.content_width()
            );
            let unprefixed = geom.unprefixed_css_custom_properties();
            assert!(unprefixed.contains("--available-width:"));
            assert!(unprefixed.contains("--available-height:"));
            assert!(unprefixed.contains("--anchor-width: 100px;"));
            assert!(unprefixed.contains("--anchor-height: 32px;"));
            assert!(unprefixed.contains("--transform-origin:"));
        });
    }

    #[cfg(feature = "native")]
    #[test]
    fn native_floating_adaptive_origin_and_logical_inline_sides() {
        use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
        use oxidase::dom::Document;
        use std::cell::RefCell;
        use std::rc::Rc;

        let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
        let attr = |name: &'static str, val: &str| Attribute {
            name: QualName::new(None, ns!(), LocalName::from(name)),
            value: val.to_string(),
        };

        let mut base_doc_raw = BaseDocument::new(DocumentConfig::default());
        {
            let mut vp = base_doc_raw.viewport_mut();
            vp.window_size = (800, 600);
            vp.hidpi_scale = 1.0;
        }
        let base_doc = Rc::new(RefCell::new(base_doc_raw));
        let doc = Document::from_base(base_doc.clone());
        {
            let mut base = base_doc.borrow_mut();
            let root_id = base.root_node().id;
            let mut mutator = base.mutate();
            let html = mutator.create_element(qname("html"), vec![]);
            let body = mutator
                .create_element(qname("body"), vec![attr("style", "margin: 0; padding: 0;")]);
            let anchor = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "adapt-anchor"),
                    attr(
                        "style",
                        "position: fixed; left: 360px; top: 260px; width: 80px; height: 40px; display: block;",
                    ),
                ],
            );
            let content_ltr = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "adapt-content-ltr"),
                    attr(
                        "style",
                        "position: fixed; width: 140px; height: 80px; display: block;",
                    ),
                ],
            );
            let content_rtl = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "adapt-content-rtl"),
                    attr("dir", "rtl"),
                    attr(
                        "style",
                        "direction: rtl; position: fixed; width: 140px; height: 80px; display: block;",
                    ),
                ],
            );
            mutator.append_children(body, &[anchor, content_ltr, content_rtl]);
            mutator.append_children(html, &[body]);
            mutator.append_children(root_id, &[html]);
        }
        doc.resolve(0.0);

        Document::with_current(doc, || {
            // Top side -> left + bottom, no translate
            let top = compute_overlay_position(&OverlayPositionConfig {
                side: PlacementSide::Top,
                align: PlacementAlign::Start,
                avoid_collisions: false,
                adaptive_origin: true,
                ..OverlayPositionConfig::new("adapt-anchor", "adapt-content-ltr")
            })
            .expect("top adaptive placement must succeed");
            let top_style = FloatingReadiness::Ready.position_style(Some(&top));
            assert!(top_style.contains("left:"));
            assert!(top_style.contains("bottom:"));
            assert!(!top_style.contains("transform: translate"));

            // InlineStart in LTR -> physical Left -> right + top, no translate
            let inline_start_ltr = compute_overlay_position(&OverlayPositionConfig {
                side: PlacementSide::InlineStart,
                align: PlacementAlign::Start,
                avoid_collisions: false,
                adaptive_origin: true,
                ..OverlayPositionConfig::new("adapt-anchor", "adapt-content-ltr")
            })
            .expect("LTR inline-start placement must succeed");
            assert_eq!(inline_start_ltr.side(), PlacementSide::Left);
            let left_style = FloatingReadiness::Ready.position_style(Some(&inline_start_ltr));
            assert!(left_style.contains("right:"));
            assert!(left_style.contains("top:"));
            assert!(!left_style.contains("transform: translate"));

            // InlineStart in RTL -> physical Right -> left + top, no translate
            let inline_start_rtl = compute_overlay_position(&OverlayPositionConfig {
                side: PlacementSide::InlineStart,
                align: PlacementAlign::Start,
                avoid_collisions: false,
                adaptive_origin: true,
                ..OverlayPositionConfig::new("adapt-anchor", "adapt-content-rtl")
            })
            .expect("RTL inline-start placement must succeed");
            assert_eq!(inline_start_rtl.side(), PlacementSide::Right);
            let right_style = FloatingReadiness::Ready.position_style(Some(&inline_start_rtl));
            assert!(right_style.contains("left:"));
            assert!(right_style.contains("top:"));
            assert!(!right_style.contains("transform: translate"));
        });
    }

    #[cfg(feature = "native")]
    #[test]
    fn native_overlay_position_excludes_arrow_height_when_disabled_and_tracks_arrow_uncentered() {
        use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
        use oxidase::dom::Document;
        use std::cell::RefCell;
        use std::rc::Rc;

        let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
        let attr = |name: &'static str, val: &str| Attribute {
            name: QualName::new(None, ns!(), LocalName::from(name)),
            value: val.to_string(),
        };

        let mut base_doc_raw = BaseDocument::new(DocumentConfig::default());
        {
            let mut vp = base_doc_raw.viewport_mut();
            vp.window_size = (800, 600);
            vp.hidpi_scale = 1.0;
        }
        let base_doc = Rc::new(RefCell::new(base_doc_raw));
        let doc = Document::from_base(base_doc.clone());

        {
            let mut base = base_doc.borrow_mut();
            let root_id = base.root_node().id;
            let mut mutator = base.mutate();
            let html = mutator.create_element(qname("html"), vec![]);
            let body = mutator
                .create_element(qname("body"), vec![attr("style", "margin: 0; padding: 0;")]);
            let anchor_centered = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "arrow-opt-anchor-centered"),
                    attr(
                        "style",
                        "position: fixed; left: 300px; top: 200px; width: 80px; height: 30px; display: block;",
                    ),
                ],
            );
            let anchor_edge = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "arrow-opt-anchor-edge"),
                    attr(
                        "style",
                        "position: fixed; left: 4px; top: 200px; width: 20px; height: 30px; display: block;",
                    ),
                ],
            );
            let content = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "arrow-opt-content"),
                    attr(
                        "style",
                        "position: fixed; width: 160px; height: 40px; display: block;",
                    ),
                ],
            );
            let arrow = mutator.create_element(
                qname("span"),
                vec![
                    attr("id", "arrow-opt-arrow"),
                    attr(
                        "style",
                        "position: absolute; width: 10px; height: 8px; display: block;",
                    ),
                ],
            );
            mutator.append_children(content, &[arrow]);
            mutator.append_children(body, &[anchor_centered, anchor_edge, content]);
            mutator.append_children(html, &[body]);
            mutator.append_children(root_id, &[html]);
        }
        doc.resolve(0.0);

        Document::with_current(doc, || {
            let mut cfg_no_arrow_offset =
                OverlayPositionConfig::new("arrow-opt-anchor-centered", "arrow-opt-content");
            assert!(cfg_no_arrow_offset.include_arrow_height_in_offset);
            cfg_no_arrow_offset.arrow_id = Some("arrow-opt-arrow");
            cfg_no_arrow_offset.side = PlacementSide::Top;
            cfg_no_arrow_offset.align = PlacementAlign::Center;
            cfg_no_arrow_offset.side_offset = 4.0;
            cfg_no_arrow_offset.avoid_collisions = false;
            cfg_no_arrow_offset.include_arrow_height_in_offset = false;

            let without_arrow_height = compute_overlay_position(&cfg_no_arrow_offset)
                .expect("placement with include_arrow_height_in_offset=false must succeed");

            // Top side: anchor.top=200, content.height=40, side_offset=4 -> y=156 (no +8 arrow_height)
            assert!(
                (without_arrow_height.geometry().y() - 156.0).abs() < 1.0,
                "Expected y ~ 156.0 when include_arrow_height_in_offset=false, got {}",
                without_arrow_height.geometry().y()
            );
            assert!(
                !without_arrow_height.arrow().uncentered(),
                "Centered arrow must report uncentered() == false"
            );

            // Anchor near left edge with collision shift + arrow_padding forces center_offset != 0
            let mut cfg_clamped =
                OverlayPositionConfig::new("arrow-opt-anchor-edge", "arrow-opt-content");
            cfg_clamped.arrow_id = Some("arrow-opt-arrow");
            cfg_clamped.side = PlacementSide::Top;
            cfg_clamped.align = PlacementAlign::Center;
            cfg_clamped.side_offset = 4.0;
            cfg_clamped.avoid_collisions = true;
            cfg_clamped.collision_padding = 8.0;
            cfg_clamped.arrow_padding = 20.0;
            cfg_clamped.include_arrow_height_in_offset = false;

            let clamped = compute_overlay_position(&cfg_clamped)
                .expect("clamped placement must succeed");
            assert!(
                clamped.arrow().uncentered(),
                "Shifted/clamped arrow with non-zero center_offset must report uncentered() == true"
            );
        });
    }

    #[test]
    fn floating_arrow_position_serde_defaults_missing_uncentered_to_false() {
        let parsed: FloatingArrowPosition =
            serde_json::from_str(r#"{"x":12.0,"y":null,"hidden":false}"#)
                .expect("legacy FloatingArrowPosition payload without uncentered must deserialize");
        assert_eq!(parsed.x(), Some(12.0));
        assert_eq!(parsed.y(), None);
        assert!(!parsed.hidden());
        assert!(!parsed.uncentered());

        let parsed_true: FloatingArrowPosition =
            serde_json::from_str(r#"{"x":12.0,"y":null,"hidden":false,"uncentered":true}"#)
                .expect("FloatingArrowPosition payload with uncentered=true must deserialize");
        assert!(parsed_true.uncentered());
    }
}
