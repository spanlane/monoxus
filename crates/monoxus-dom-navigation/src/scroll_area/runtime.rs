use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
pub use monoxus_core::scroll_area::{
    ScrollAreaHostAdapter, ScrollMetricsSnapshot, compute_forwarded_wheel_scroll,
    forward_wheel_to_viewport_with_adapter, should_consume_scrollbar_wheel,
    use_scroll_area_runtime_with_host,
};

use monoxus_dom_foundation::foundation::{
    browser::{
        ElementScrollMetrics, WatcherGuard, get_element_computed_box_insets,
        get_element_scroll_metrics,
        pointer::{
            try_release_pointer_capture as foundation_release_pointer_capture,
            try_set_pointer_capture as foundation_set_pointer_capture,
        },
        set_element_scroll_position, set_element_style_property, start_element_scroll_monitor,
    },
    host::dom_host,
    shared::{Direction, Orientation},
};

use super::{
    state::get_thumb_offset_from_scroll_for_orientation,
    types::{OverflowEdges, ScrollAreaSizes, ScrollbarPadding},
};

pub type ScrollAreaRuntime = monoxus_core::scroll_area::ScrollAreaRuntime<ElementScrollMetrics>;

fn dom_metrics_to_snapshot(m: ElementScrollMetrics) -> ScrollMetricsSnapshot {
    ScrollMetricsSnapshot {
        scroll_left: m.scroll_left,
        scroll_top: m.scroll_top,
        scroll_width: m.scroll_width,
        scroll_height: m.scroll_height,
        client_width: m.client_width,
        client_height: m.client_height,
    }
}

fn snapshot_to_dom_metrics(s: ScrollMetricsSnapshot) -> ElementScrollMetrics {
    ElementScrollMetrics {
        scroll_left: s.scroll_left,
        scroll_top: s.scroll_top,
        scroll_width: s.scroll_width,
        scroll_height: s.scroll_height,
        client_width: s.client_width,
        client_height: s.client_height,
    }
}

struct DomScrollAreaHost;

impl ScrollAreaHostAdapter for DomScrollAreaHost {
    fn read_scroll_metrics(&self, viewport_id: &str) -> Option<ScrollMetricsSnapshot> {
        get_element_scroll_metrics(viewport_id).map(dom_metrics_to_snapshot)
    }

    fn set_scroll_position(&self, viewport_id: &str, left: f64, top: f64) -> bool {
        set_element_scroll_position(viewport_id, left, top)
    }

    fn set_overflow_edge_vars(&self, viewport_id: &str, edges: OverflowEdges) {
        set_element_style_property(
            viewport_id,
            "--scroll-area-overflow-x-start",
            &format!("{}px", edges.x_start),
        );
        set_element_style_property(
            viewport_id,
            "--scroll-area-overflow-x-end",
            &format!("{}px", edges.x_end),
        );
        set_element_style_property(
            viewport_id,
            "--scroll-area-overflow-y-start",
            &format!("{}px", edges.y_start),
        );
        set_element_style_property(
            viewport_id,
            "--scroll-area-overflow-y-end",
            &format!("{}px", edges.y_end),
        );
    }
}

static DOM_SCROLL_AREA_HOST: DomScrollAreaHost = DomScrollAreaHost;

pub fn use_scroll_area_runtime() -> ScrollAreaRuntime {
    use_scroll_area_runtime_with_host(
        dom_host(),
        &DOM_SCROLL_AREA_HOST,
        dom_metrics_to_snapshot,
        snapshot_to_dom_metrics,
    )
}

pub fn try_set_pointer_capture(
    evt: &PointerData,
    mounted_el: Option<&oxidase::Element>,
) -> Option<i32> {
    foundation_set_pointer_capture(evt, mounted_el)
}

pub fn try_release_pointer_capture(
    evt_opt: Option<&PointerEvent>,
    mounted_el: Option<&oxidase::Element>,
    captured_pid: Option<i32>,
) {
    foundation_release_pointer_capture(evt_opt, mounted_el, captured_pid)
}

pub fn forward_wheel_to_viewport_with_dir(
    viewport_id: &str,
    delta_x: f64,
    delta_y: f64,
    orientation: Orientation,
    dir: Direction,
) -> bool {
    forward_wheel_to_viewport_with_adapter(
        &DOM_SCROLL_AREA_HOST,
        viewport_id,
        delta_x,
        delta_y,
        orientation,
        dir,
    )
}

pub fn forward_wheel_to_viewport(
    viewport_id: &str,
    delta_x: f64,
    delta_y: f64,
    orientation: Orientation,
) -> bool {
    forward_wheel_to_viewport_with_dir(viewport_id, delta_x, delta_y, orientation, Direction::Ltr)
}

pub(crate) fn measure_scrollbar_padding(
    scrollbar_id: &str,
    thumb_id: &str,
    orientation: Orientation,
) -> ScrollbarPadding {
    let sb = get_element_computed_box_insets(scrollbar_id).unwrap_or_default();
    let thumb = if thumb_id.is_empty() {
        Default::default()
    } else {
        get_element_computed_box_insets(thumb_id).unwrap_or_default()
    };
    let (start, end) = match orientation {
        Orientation::Horizontal => (
            sb.border.left + sb.padding.left + thumb.margin.left,
            sb.border.right + sb.padding.right + thumb.margin.right,
        ),
        Orientation::Vertical | Orientation::Both => (
            sb.border.top + sb.padding.top + thumb.margin.top,
            sb.border.bottom + sb.padding.bottom + thumb.margin.bottom,
        ),
    };
    ScrollbarPadding::new(
        if start.is_finite() {
            start.max(0.0)
        } else {
            0.0
        },
        if end.is_finite() { end.max(0.0) } else { 0.0 },
    )
}

fn format_thumb_transform(
    current_scroll: f64,
    current_sizes: ScrollAreaSizes,
    orientation: Orientation,
    dir: Direction,
) -> String {
    let offset =
        get_thumb_offset_from_scroll_for_orientation(current_scroll, current_sizes, orientation, dir);
    match orientation {
        Orientation::Horizontal => format!("translate3d({offset}px, 0, 0)"),
        Orientation::Vertical | Orientation::Both => format!("translate3d(0, {offset}px, 0)"),
    }
}

pub fn start_unlinked_scroll_sync(
    relationships: Signal<crate::scroll_area::relationships::ScrollAreaRelationships>,
    thumb_id_sig: Signal<String>,
    orientation: Orientation,
    dir: Direction,
    sizes: Signal<ScrollAreaSizes>,
) -> WatcherGuard {
    let vid = relationships.peek().viewport_id().to_string();
    let initial_scroll = if let Some(metrics) = get_element_scroll_metrics(&vid) {
        let current_scroll = match orientation {
            Orientation::Horizontal => metrics.scroll_left,
            Orientation::Vertical | Orientation::Both => metrics.scroll_top,
        };
        let tid = thumb_id_sig.peek().clone();
        let transform = format_thumb_transform(current_scroll, *sizes.peek(), orientation, dir);
        set_element_style_property(&tid, "transform", &transform);
        current_scroll
    } else {
        f64::NAN
    };

    let prev_scroll = Rc::new(Cell::new(initial_scroll));
    start_element_scroll_monitor(&vid, move || {
        let vid_cur = relationships.peek().viewport_id().to_string();
        let tid = thumb_id_sig.peek().clone();
        if let Some(metrics) = get_element_scroll_metrics(&vid_cur) {
            let current_scroll = match orientation {
                Orientation::Horizontal => metrics.scroll_left,
                Orientation::Vertical | Orientation::Both => metrics.scroll_top,
            };
            if current_scroll != prev_scroll.get() {
                prev_scroll.set(current_scroll);
                let transform =
                    format_thumb_transform(current_scroll, *sizes.peek(), orientation, dir);
                set_element_style_property(&tid, "transform", &transform);
            }
        }
    })
}

pub fn spawn_unlinked_scroll_sync(
    relationships: Signal<crate::scroll_area::relationships::ScrollAreaRelationships>,
    thumb_id_sig: Signal<String>,
    orientation: Orientation,
    dir: Direction,
    sizes: Signal<ScrollAreaSizes>,
    is_active: Rc<Cell<bool>>,
) {
    spawn(async move {
        let mut prev_scroll = f64::NAN;
        while is_active.get() {
            oxidase::frame::next_frame().await;
            if !is_active.get() {
                break;
            }
            let vid = relationships.peek().viewport_id().to_string();
            let tid = thumb_id_sig.peek().clone();
            if let Some(metrics) = get_element_scroll_metrics(&vid) {
                let current_scroll = match orientation {
                    Orientation::Horizontal => metrics.scroll_left,
                    Orientation::Vertical | Orientation::Both => metrics.scroll_top,
                };
                if current_scroll != prev_scroll {
                    prev_scroll = current_scroll;
                    let transform =
                        format_thumb_transform(current_scroll, *sizes.peek(), orientation, dir);
                    set_element_style_property(&tid, "transform", &transform);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scroll_area::types::ScrollAreaType;

    #[test]
    fn format_thumb_transform_uses_orientation_aware_rtl_direction() {
        let sizes = ScrollAreaSizes::new(1000.0, 200.0, 200.0, Default::default());
        // Vertical in RTL still maps scrollTop in [0, 800] -> [0, 160].
        assert_eq!(
            format_thumb_transform(400.0, sizes, Orientation::Vertical, Direction::Rtl),
            "translate3d(0, 80px, 0)"
        );
        // Horizontal in RTL maps scrollLeft in [-800, 0] -> [-160, 0].
        assert_eq!(
            format_thumb_transform(-400.0, sizes, Orientation::Horizontal, Direction::Rtl),
            "translate3d(-80px, 0, 0)"
        );
    }

    #[test]
    fn scroll_area_runtime_hover_drag_blocks_hide_until_drag_end() {
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || {
            let mut rt = ScrollAreaRuntime::new_with_adapter(
                &DOM_SCROLL_AREA_HOST,
                dom_metrics_to_snapshot,
                snapshot_to_dom_metrics,
            );
            rt.set_pointer_inside(true);
            rt.hover_visible.set(true);

            // Start drag and leave root: hover hide must not be scheduled while dragging.
            rt.begin_drag();
            assert!(rt.is_dragging());
            let gen_before_leave = *rt.hide_timer_gen.peek();
            rt.set_pointer_inside(false);
            rt.schedule_hover_hide(50);
            assert_eq!(
                *rt.hide_timer_gen.peek(),
                gen_before_leave,
                "hover hide timer must not arm while dragging"
            );
            assert!(rt.hover_visible());

            // End drag while pointer is still outside: hover hide timer arms.
            rt.end_drag(ScrollAreaType::Hover, 50);
            assert!(!rt.is_dragging());
            assert_eq!(
                *rt.hide_timer_gen.peek(),
                gen_before_leave.wrapping_add(1),
                "hover hide timer must arm on drag end when pointer is outside"
            );

            // Re-entering before delay cancels pending hide.
            let gen_after_end = *rt.hide_timer_gen.peek();
            rt.set_pointer_inside(true);
            rt.cancel_hover_hide();
            assert_eq!(
                *rt.hide_timer_gen.peek(),
                gen_after_end.wrapping_add(1),
                "pointer re-enter must cancel pending hover hide"
            );
        });
    }
}
