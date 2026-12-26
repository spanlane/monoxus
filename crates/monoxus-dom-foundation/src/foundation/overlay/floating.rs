use dioxus::prelude::*;

pub use monoxus_core::foundation::overlay::floating::{
    FloatingHandle, FloatingMonitorSpec, FloatingScrollPolicy, HostGuardSlot,
    PortalTeleportRecalcContext, use_floating_layer_with_host, use_host_guard_slot,
};
pub use ui_sdk::foundation::overlay::floating::*;

use crate::foundation::{host::dom_host, shared::Direction};

/// Returns the host-appropriate default floating positioning method.
///
/// Web defaults to `Absolute` so floating overlays track document scroll in CSS without
/// JS scroll-reposition jitter. Blitz Native coerces to `Fixed` until full Web-parity
/// `offsetParent` geometry is available (`spanlane/blitz#62`).
pub const fn default_floating_position_method() -> FloatingPositionMethod {
    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
    {
        FloatingPositionMethod::Fixed
    }
    #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
    {
        FloatingPositionMethod::Absolute
    }
}

/// Resolves an optional requested [`FloatingPositionMethod`] into the effective runtime
/// strategy for the active host (`Absolute` default on Web, coerced to `Fixed` on Blitz Native).
pub const fn resolve_effective_position_method(
    requested: Option<FloatingPositionMethod>,
) -> FloatingPositionMethod {
    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
    {
        let _ = requested;
        FloatingPositionMethod::Fixed
    }
    #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
    {
        match requested {
            Some(method) => method,
            None => default_floating_position_method(),
        }
    }
}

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
    pub wrapper_id: Option<&'a str>,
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
            wrapper_id: None,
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
            position_method: default_floating_position_method(),
            collision_avoidance: None,
            shift_root_boundary: None,
            limit_shift: true,
            adaptive_origin: false,
            emit_unprefixed_vars: false,
            include_arrow_height_in_offset: true,
        }
    }

    pub fn with_wrapper_id(mut self, wrapper_id: &'a str) -> Self {
        self.wrapper_id = Some(wrapper_id);
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VirtualOverlayPositionConfig<'a> {
    pub anchor: OverlayAnchor<'a>,
    pub content_id: &'a str,
    pub wrapper_id: Option<&'a str>,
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
            wrapper_id: None,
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
            position_method: default_floating_position_method(),
            collision_avoidance: None,
            shift_root_boundary: None,
            limit_shift: true,
            adaptive_origin: false,
            emit_unprefixed_vars: false,
            include_arrow_height_in_offset: true,
        }
    }

    pub fn with_wrapper_id(mut self, wrapper_id: &'a str) -> Self {
        self.wrapper_id = Some(wrapper_id);
        self
    }
}

impl<'a> From<&OverlayPositionConfig<'a>> for VirtualOverlayPositionConfig<'a> {
    fn from(config: &OverlayPositionConfig<'a>) -> Self {
        Self {
            anchor: OverlayAnchor::Element(config.anchor_id),
            content_id: config.content_id,
            wrapper_id: config.wrapper_id,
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
    use floating_rs::geometry::{ElementOrVirtual, Rect as FloatingRect, StaticVirtualElement};
    use floating_rs::types::{
        Boundary as FloatingBoundary, GetClippingRectArgs, RootBoundary as FloatingRootBoundary,
    };
    use oxidase::floating::{FloatingPlatform, HostFloatingPlatform};

    let platform = HostFloatingPlatform::current()?;
    let content_str = config.content_id.to_string();
    let floating_str = config
        .wrapper_id
        .filter(|id| !id.is_empty() && platform.get_dimensions(id).is_ok())
        .map(str::to_owned)
        .or_else(|| {
            oxidase::dom::Document::current()
                .and_then(|d| d.element_by_id(config.content_id))
                .and_then(|el| el.parent_element())
                .filter(|p| {
                    p.get_attribute("data-monoxus-floating-content-wrapper")
                        .is_some()
                })
                .and_then(|p| p.id())
                .filter(|id| !id.is_empty() && platform.get_dimensions(id).is_ok())
        })
        .unwrap_or_else(|| config.content_id.to_string());

    let anchor_id_owned = match config.anchor {
        OverlayAnchor::Element(anchor_id) => {
            platform.get_dimensions(anchor_id).ok()?;
            platform.get_dimensions(&floating_str).ok()?;
            Some(anchor_id.to_owned())
        }
        OverlayAnchor::VirtualPoint { .. } => {
            platform.get_dimensions(&floating_str).ok()?;
            None
        }
    };

    let direction = if platform.is_rtl(&content_str) {
        Direction::Rtl
    } else {
        Direction::Ltr
    };

    let arrow_id_owned = config.arrow_id.map(str::to_owned);
    let arrow_element = arrow_id_owned.as_ref().map(|aid| {
        let dims = platform.get_dimensions(aid).ok();
        let w = dims
            .as_ref()
            .map(|d| d.width as f32)
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);
        let h = dims
            .as_ref()
            .map(|d| d.height as f32)
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);
        (aid, Size::new(w, h))
    });

    let boundary = if let Some(bid) = config.boundary_id {
        FloatingBoundary::Element(bid.to_string())
    } else {
        FloatingBoundary::ClippingAncestors
    };

    let enable_size = config.emit_unprefixed_vars
        || config.adaptive_origin
        || config.collision_avoidance.is_some();
    let fallback_clip_rect = (!enable_size).then(|| {
        let clip_rect = platform
            .get_clipping_rect(&floating_str, boundary.clone())
            .unwrap_or_default();
        Rect::new(
            clip_rect.x as f32,
            clip_rect.y as f32,
            clip_rect.width as f32,
            clip_rect.height as f32,
        )
    });

    let containing_block_offset = if config.position_method == FloatingPositionMethod::Fixed {
        fixed_containing_wrapper_offset(&content_str)
    } else {
        (0.0, 0.0)
    };

    let strategy = match config.position_method {
        FloatingPositionMethod::Absolute => floating_rs::geometry::Strategy::Absolute,
        FloatingPositionMethod::Fixed => floating_rs::geometry::Strategy::Fixed,
    };

    let container_size_for_adaptive_origin = config.adaptive_origin.then(|| {
        let offset_parent =
            floating_rs::types::Platform::<String, ()>::get_offset_parent(&platform, &floating_str);
        match (config.position_method, offset_parent) {
            (
                FloatingPositionMethod::Absolute,
                Some(floating_rs::geometry::OwnedElementOrWindow::Element(parent_id)),
            ) => {
                let dims = floating_rs::types::Platform::<String, ()>::get_dimensions(
                    &platform, &parent_id,
                );
                Size::new(dims.width as f32, dims.height as f32)
            }
            _ => {
                let vp = floating_rs::types::Platform::<String, ()>::get_clipping_rect(
                    &platform,
                    GetClippingRectArgs {
                        element: &floating_str,
                        boundary: FloatingBoundary::RootViewport,
                        root_boundary: FloatingRootBoundary::LayoutViewport,
                        strategy,
                    },
                );
                Size::new(vp.width as f32, vp.height as f32)
            }
        }
    });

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
            let virtual_rect =
                FloatingRect::new(x as f64, y as f64, width as f64, height as f64);
            let mut virtual_el = StaticVirtualElement::new(virtual_rect);
            if let Some(ctx_id) = context_element_id {
                virtual_el = virtual_el.with_context_element(ctx_id.to_string());
            }
            virtual_el.into()
        }
        (None, OverlayAnchor::Element(_)) => unreachable!(),
    };

    let pipeline_config = FloatingPipelineConfig {
        side: config.side,
        align: config.align,
        direction,
        side_offset: config.side_offset,
        align_offset: config.align_offset,
        use_legacy_cross_axis: false,
        avoid_collisions: config.avoid_collisions,
        collision_padding: config.collision_padding,
        collision_avoidance: config.collision_avoidance,
        shift_root_boundary: config.shift_root_boundary.clone(),
        limit_shift: config.limit_shift,
        sticky: if config.sticky {
            StickyStrategy::Always
        } else {
            StickyStrategy::Partial
        },
        shift_cross_axis_on_virtual_point: false,
        enable_size,
        arrow_padding: config.arrow_padding,
        include_arrow_height_in_offset: config.include_arrow_height_in_offset,
        hide_when_detached: config.hide_when_detached,
        hide_padding_when_explicit_boundary: Some(config.collision_padding),
        is_virtual_point: matches!(config.anchor, OverlayAnchor::VirtualPoint { .. }),
        position_method: config.position_method,
        adaptive_origin: config.adaptive_origin,
        namespace: config.namespace.unwrap_or(GeometryVars::DEFAULT_NAMESPACE),
        css_prefix: "monoxus",
    };

    Some(compute_floating_position_with_platform(
        &platform,
        reference,
        &floating_str,
        boundary,
        arrow_element,
        container_size_for_adaptive_origin,
        containing_block_offset,
        fallback_clip_rect,
        &pipeline_config,
    ))
}

/// Shared zero-overhead floating placement runtime hook delegating to
/// [`use_floating_layer_with_host`] over [`dom_host`].
pub fn use_floating_layer(
    active: bool,
    spec: FloatingMonitorSpec,
    on_scroll_close: Option<EventHandler<()>>,
) -> FloatingHandle {
    use_floating_layer_with_host(dom_host(), active, spec, on_scroll_close)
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

    #[cfg(feature = "native")]
    #[test]
    fn native_absolute_position_with_wrapper_id_guards_and_offset_parent_alignment() {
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

        let wrapper_node_id;
        {
            let mut base = base_doc.borrow_mut();
            let root_id = base.root_node().id;
            let mut mutator = base.mutate();
            let html = mutator.create_element(qname("html"), vec![]);
            let body = mutator
                .create_element(qname("body"), vec![attr("style", "margin: 0; padding: 0;")]);
            let offset_parent = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "abs-offset-parent"),
                    attr(
                        "style",
                        "position: relative; margin-left: 100px; margin-top: 80px; width: 500px; height: 400px; display: block;",
                    ),
                ],
            );
            let anchor = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "abs-anchor"),
                    attr(
                        "style",
                        "position: absolute; left: 40px; top: 50px; width: 120px; height: 40px; display: block;",
                    ),
                ],
            );
            let wrapper = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "abs-wrapper"),
                    attr(
                        "style",
                        "position: absolute; left: 0px; top: 0px; width: 160px; height: 80px; transform: translate(25px, 35px); display: block;",
                    ),
                ],
            );
            wrapper_node_id = wrapper;
            let content = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "abs-content"),
                    attr("style", "width: 160px; height: 80px; display: block;"),
                ],
            );
            mutator.append_children(wrapper, &[content]);
            mutator.append_children(offset_parent, &[anchor, wrapper]);
            mutator.append_children(body, &[offset_parent]);
            mutator.append_children(html, &[body]);
            mutator.append_children(root_id, &[html]);
        }
        doc.resolve(0.0);

        Document::with_current(doc.clone(), || {
            // 1. Missing anchor must still return None (never silent (0, 0)).
            let missing_anchor = compute_overlay_position(&OverlayPositionConfig {
                position_method: FloatingPositionMethod::Absolute,
                ..OverlayPositionConfig::new("missing-anchor", "abs-content")
                    .with_wrapper_id("abs-wrapper")
            });
            assert_eq!(
                missing_anchor, None,
                "missing anchor must return None under Absolute strategy"
            );

            // 2. Missing floating element must return None for both Element and VirtualPoint.
            let missing_floating_el = compute_overlay_position(&OverlayPositionConfig {
                position_method: FloatingPositionMethod::Absolute,
                ..OverlayPositionConfig::new("abs-anchor", "missing-content")
                    .with_wrapper_id("missing-wrapper")
            });
            assert_eq!(missing_floating_el, None);

            let missing_floating_vp =
                compute_virtual_overlay_position(&VirtualOverlayPositionConfig {
                    position_method: FloatingPositionMethod::Absolute,
                    ..VirtualOverlayPositionConfig::new(
                        OverlayAnchor::VirtualPoint {
                            x: 150.0,
                            y: 120.0,
                            width: 10.0,
                            height: 10.0,
                            context_element_id: None,
                        },
                        "missing-content",
                    )
                    .with_wrapper_id("missing-wrapper")
                });
            assert_eq!(missing_floating_vp, None);

            // 3. Missing wrapper_id falls back to existing content_id.
            let fallback_placed = compute_overlay_position(&OverlayPositionConfig {
                position_method: FloatingPositionMethod::Absolute,
                side: PlacementSide::Bottom,
                align: PlacementAlign::Center,
                side_offset: 6.0,
                avoid_collisions: true,
                collision_padding: 8.0,
                ..OverlayPositionConfig::new("abs-anchor", "abs-content")
                    .with_wrapper_id("nonexistent-wrapper")
            });
            assert!(
                fallback_placed.is_some(),
                "nonexistent wrapper_id must fall back to content_id"
            );

            // 4. Valid wrapper_id under Absolute strategy aligns against offsetParent with
            // consistent transform_origin, arrow_offset, and viewport-converted available_size.
            let cfg = OverlayPositionConfig {
                position_method: FloatingPositionMethod::Absolute,
                side: PlacementSide::Bottom,
                align: PlacementAlign::Center,
                side_offset: 6.0,
                avoid_collisions: true,
                collision_padding: 8.0,
                ..OverlayPositionConfig::new("abs-anchor", "abs-content")
                    .with_wrapper_id("abs-wrapper")
            };
            let first = compute_overlay_position(&cfg)
                .expect("Absolute placement with wrapper_id must succeed");
            assert_eq!(first.position_method(), FloatingPositionMethod::Absolute);

            let g1 = first.geometry();
            // Anchor is at (40, 50) 120x40 inside offsetParent; content is 160x80.
            // Bottom-Center with side_offset=6 => x = 40 + (120 - 160)/2 = 20, y = 50 + 40 + 6 = 96.
            assert!(
                (g1.x() - 20.0).abs() < 1.0 && (g1.y() - 96.0).abs() < 1.0,
                "Expected offsetParent-relative coords ~(20, 96), got ({}, {})",
                g1.x(),
                g1.y()
            );
            assert!(
                (g1.transform_origin_x() - 80.0).abs() < 1.0
                    && g1.transform_origin_y().abs() < 1.0,
                "Expected transform_origin ~(80, 0), got ({}, {})",
                g1.transform_origin_x(),
                g1.transform_origin_y()
            );
            let arrow_x = first
                .arrow()
                .x()
                .expect("arrow x must be computed for Bottom placement");
            assert!(
                (0.0..=160.0).contains(&arrow_x) && (arrow_x - 80.0).abs() < 1.0,
                "Expected arrow_x ~80.0 within [0, 160], got {arrow_x}"
            );
            // Viewport height is 600, offsetParent top is 80, wrapper y is 96 => viewport top is 176.
            // Available height = 600 - 176 - 8 (padding) = 416 (NOT 600 - 96 - 8 = 496).
            assert!(
                g1.available_height() > 0.0 && (g1.available_height() - 416.0).abs() < 2.0,
                "Expected viewport-converted available_height ~416.0, got {}",
                g1.available_height()
            );

            // 5. Idempotency check: apply the computed translate(x, y) to wrapper and recompute.
            // Must produce identical (x, y) with zero self-wrapper offsetParent feedback drift.
            let next_style = format!(
                "position: absolute; left: 0px; top: 0px; width: 160px; height: 80px; transform: translate({}px, {}px); display: block;",
                g1.x(),
                g1.y()
            );
            {
                let mut base = base_doc.borrow_mut();
                let mut mutator = base.mutate();
                mutator.set_attribute(
                    wrapper_node_id,
                    QualName::new(None, ns!(), LocalName::from("style")),
                    &next_style,
                );
            }
            doc.resolve(0.0);

            let second = compute_overlay_position(&cfg)
                .expect("Repeated Absolute placement must succeed");
            let g2 = second.geometry();
            assert!(
                (g2.x() - g1.x()).abs() < 0.5 && (g2.y() - g1.y()).abs() < 0.5,
                "Self-wrapper loop drift detected: first=({}, {}), second=({}, {})",
                g1.x(),
                g1.y(),
                g2.x(),
                g2.y()
            );
        });
    }

    #[test]
    fn default_and_resolve_effective_position_method_match_host_policy() {
        #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
        let expected_default = FloatingPositionMethod::Fixed;
        #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
        let expected_default = FloatingPositionMethod::Absolute;

        assert_eq!(default_floating_position_method(), expected_default);
        assert_eq!(resolve_effective_position_method(None), expected_default);
        assert_eq!(
            resolve_effective_position_method(Some(FloatingPositionMethod::Fixed)),
            FloatingPositionMethod::Fixed
        );
        assert_eq!(
            resolve_effective_position_method(Some(FloatingPositionMethod::Absolute)),
            expected_default
        );

        assert_eq!(
            OverlayPositionConfig::new("a", "c").position_method,
            expected_default
        );
        assert_eq!(
            VirtualOverlayPositionConfig::new(OverlayAnchor::Element("a"), "c").position_method,
            expected_default
        );
        assert_eq!(
            FloatingMonitorSpec::new_with_host(crate::foundation::host::DOM_HOST, "a", "c")
                .position_method,
            expected_default
        );
    }

    #[cfg(feature = "native")]
    #[test]
    fn native_absolute_position_auto_detects_direct_parent_wrapper_and_ignores_outer_ancestor() {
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

        let direct_wrapper_node_id;
        {
            let mut base = base_doc.borrow_mut();
            let root_id = base.root_node().id;
            let mut mutator = base.mutate();
            let html = mutator.create_element(qname("html"), vec![]);
            let body = mutator
                .create_element(qname("body"), vec![attr("style", "margin: 0; padding: 0;")]);
            let offset_parent = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "auto-offset-parent"),
                    attr(
                        "style",
                        "position: relative; margin-left: 100px; margin-top: 80px; width: 500px; height: 400px; display: block;",
                    ),
                ],
            );
            let anchor = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "auto-anchor"),
                    attr(
                        "style",
                        "position: absolute; left: 40px; top: 50px; width: 120px; height: 40px; display: block;",
                    ),
                ],
            );

            // Direct-parent wrapper carrying `data-monoxus-floating-content-wrapper`.
            let direct_wrapper = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "direct-wrapper"),
                    attr("data-monoxus-floating-content-wrapper", ""),
                    attr(
                        "style",
                        "position: absolute; left: 0px; top: 0px; width: 160px; height: 80px; transform: translate(25px, 35px); display: block;",
                    ),
                ],
            );
            direct_wrapper_node_id = direct_wrapper;
            let direct_content = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "direct-content"),
                    attr("style", "width: 160px; height: 80px; display: block;"),
                ],
            );
            mutator.append_children(direct_wrapper, &[direct_content]);

            // Outer ancestor wrapper -> intermediate container -> non-wrapped floating positioner
            // (e.g. ToastPositioner / NavigationMenuPositioner nested inside an outer overlay).
            let outer_wrapper = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "outer-wrapper"),
                    attr("data-monoxus-floating-content-wrapper", ""),
                    attr(
                        "style",
                        "position: absolute; left: 0px; top: 0px; width: 300px; height: 200px; display: block;",
                    ),
                ],
            );
            let intermediate = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "intermediate-container"),
                    attr(
                        "style",
                        "position: relative; width: 300px; height: 200px; display: block;",
                    ),
                ],
            );
            let non_wrapped_content = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "non-wrapped-content"),
                    attr(
                        "style",
                        "position: absolute; left: 0px; top: 0px; width: 100px; height: 40px; display: block;",
                    ),
                ],
            );
            mutator.append_children(intermediate, &[non_wrapped_content]);
            mutator.append_children(outer_wrapper, &[intermediate]);

            mutator.append_children(offset_parent, &[anchor, direct_wrapper, outer_wrapper]);
            mutator.append_children(body, &[offset_parent]);
            mutator.append_children(html, &[body]);
            mutator.append_children(root_id, &[html]);
        }
        doc.resolve(0.0);

        Document::with_current(doc.clone(), || {
            // 1. Direct-parent wrapper auto-detection with wrapper_id: None.
            let direct_cfg = OverlayPositionConfig {
                position_method: FloatingPositionMethod::Absolute,
                side: PlacementSide::Bottom,
                align: PlacementAlign::Center,
                side_offset: 6.0,
                avoid_collisions: true,
                collision_padding: 8.0,
                ..OverlayPositionConfig::new("auto-anchor", "direct-content")
            };
            assert_eq!(direct_cfg.wrapper_id, None);
            let first = compute_overlay_position(&direct_cfg)
                .expect("direct-parent wrapper auto-detection must succeed");
            let g1 = first.geometry();
            // Anchor is (40, 50) 120x40; wrapper is 160x80 => Bottom-Center +6 => (20, 96).
            assert!(
                (g1.x() - 20.0).abs() < 1.0 && (g1.y() - 96.0).abs() < 1.0,
                "Expected direct-parent wrapper offsetParent coords ~(20, 96), got ({}, {})",
                g1.x(),
                g1.y()
            );

            // Idempotency after applying translate(x, y) to the auto-detected direct wrapper.
            let next_style = format!(
                "position: absolute; left: 0px; top: 0px; width: 160px; height: 80px; transform: translate({}px, {}px); display: block;",
                g1.x(),
                g1.y()
            );
            {
                let mut base = base_doc.borrow_mut();
                let mut mutator = base.mutate();
                mutator.set_attribute(
                    direct_wrapper_node_id,
                    QualName::new(None, ns!(), LocalName::from("style")),
                    &next_style,
                );
            }
            doc.resolve(0.0);

            let second = compute_overlay_position(&direct_cfg)
                .expect("repeated auto-detected wrapper placement must succeed");
            let g2 = second.geometry();
            assert!(
                (g2.x() - g1.x()).abs() < 0.5 && (g2.y() - g1.y()).abs() < 0.5,
                "Auto-detected direct wrapper must be idempotent: first=({}, {}), second=({}, {})",
                g1.x(),
                g1.y(),
                g2.x(),
                g2.y()
            );

            // 2. Non-wrapped floating element inside an outer ancestor wrapper must NOT adopt
            // `outer-wrapper` (300x200); it must measure and position `non-wrapped-content` (100x40).
            let non_wrapped_cfg = OverlayPositionConfig {
                position_method: FloatingPositionMethod::Absolute,
                side: PlacementSide::Bottom,
                align: PlacementAlign::Center,
                side_offset: 6.0,
                avoid_collisions: false,
                ..OverlayPositionConfig::new("auto-anchor", "non-wrapped-content")
            };
            let placed_non_wrapped = compute_overlay_position(&non_wrapped_cfg)
                .expect("non-wrapped floating placement must succeed");
            let gn = placed_non_wrapped.geometry();
            assert!(
                (gn.content_width() - 100.0).abs() < 1.0
                    && (gn.content_height() - 40.0).abs() < 1.0,
                "Non-wrapped floating element must use its own 100x40 dimensions, not outer-wrapper 300x200; got ({}, {})",
                gn.content_width(),
                gn.content_height()
            );
            // Bottom-Center of 120px anchor with 100px content => x = 40 + (120 - 100)/2 = 50
            // (if outer-wrapper 300px were hijacked, x would be 40 + (120 - 300)/2 = -50).
            assert!(
                (gn.x() - 50.0).abs() < 1.0,
                "Non-wrapped floating element must not adopt outer ancestor wrapper: expected x ~50, got {}",
                gn.x()
            );
        });
    }
}
