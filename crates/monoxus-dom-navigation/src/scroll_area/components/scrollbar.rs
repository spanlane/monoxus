use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    browser::{
        DocumentPointerStreamGuard, ElementSize, ResizeObserverBox, WatcherGuard,
        get_element_client_rect, get_element_scroll_metrics, restore_body_user_select,
        set_body_user_select_none, set_element_scroll_position, start_document_pointer_stream,
        start_document_pointer_up_observer, start_resize_monitor,
    },
    compose::{collect_user_attrs, merge_props},
    overlay::use_presence,
    shared::{Direction, Orientation},
    state::sync_signal,
};

use super::{
    super::{
        attrs::ScrollAreaScrollbarAttributes,
        runtime::{
            ScrollAreaRuntime, forward_wheel_to_viewport_with_dir, measure_scrollbar_padding,
            try_release_pointer_capture, try_set_pointer_capture,
        },
        state::{
            format_scroll_area_thumb_css_vars, get_scroll_position_from_pointer_for_orientation,
            get_thumb_size, is_overflowing, is_scrollbar_visible, transition_scroll_state,
        },
        types::{
            DEFAULT_SCROLLING_TIMEOUT_MS, OverflowEdgeThreshold, ScrollAreaSizes,
            ScrollAreaStateEvent, ScrollAreaType, ScrollbarPadding,
        },
    },
    ScrollAreaContext, ScrollbarContext,
};

#[derive(Clone, PartialEq, Props)]
pub struct ScrollAreaScrollbarProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = Orientation::Vertical)]
    pub orientation: Orientation,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub children: Element,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[allow(clippy::too_many_arguments)]
fn apply_pointer_scroll(
    viewport_id: &str,
    scrollbar_id: &str,
    client_x: f64,
    client_y: f64,
    offset: f64,
    orientation: Orientation,
    dir: Direction,
    threshold: OverflowEdgeThreshold,
    sizes: Signal<ScrollAreaSizes>,
    mut runtime: ScrollAreaRuntime,
) -> bool {
    let Some(rect) = get_element_client_rect(scrollbar_id) else {
        return false;
    };
    let pointer_pos = match orientation {
        Orientation::Horizontal => client_x - rect.x,
        Orientation::Vertical | Orientation::Both => client_y - rect.y,
    };
    let mut cur_sizes = *sizes.peek();
    if cur_sizes.scrollbar_size <= 0.0 {
        let measured = match orientation {
            Orientation::Horizontal => rect.width,
            Orientation::Vertical | Orientation::Both => rect.height,
        };
        if measured > 0.0 {
            cur_sizes.scrollbar_size = measured;
            let mut sizes_sig = sizes;
            if let Ok(mut guard) = sizes_sig.try_write() {
                guard.scrollbar_size = measured;
            }
        }
    }
    let target_scroll = get_scroll_position_from_pointer_for_orientation(
        pointer_pos,
        offset,
        cur_sizes,
        orientation,
        dir,
    );
    let metrics_peek = get_element_scroll_metrics(viewport_id)
        .or_else(|| runtime.viewport_metrics.try_peek().ok().and_then(|m| *m));
    let scrolled = match orientation {
        Orientation::Horizontal => {
            let cur_top = metrics_peek.map(|m| m.scroll_top).unwrap_or(0.0);
            set_element_scroll_position(viewport_id, target_scroll, cur_top)
        }
        Orientation::Vertical | Orientation::Both => {
            let cur_left = metrics_peek.map(|m| m.scroll_left).unwrap_or(0.0);
            set_element_scroll_position(viewport_id, cur_left, target_scroll)
        }
    };
    if !scrolled {
        return false;
    }
    if let Some(m) = get_element_scroll_metrics(viewport_id) {
        runtime.viewport_metrics.set(Some(m));
        runtime.sync_overflow_from_metrics(viewport_id, m, dir, threshold);
        runtime.trigger_scrolling(
            orientation == Orientation::Horizontal,
            orientation != Orientation::Horizontal,
            DEFAULT_SCROLLING_TIMEOUT_MS,
        );
        true
    } else {
        false
    }
}

fn stop_drag_guards(
    doc_move_guard: &Rc<RefCell<DocumentPointerStreamGuard>>,
    doc_up_guard: &Rc<RefCell<WatcherGuard>>,
) {
    std::mem::take(&mut *doc_move_guard.borrow_mut()).stop();
    std::mem::replace(&mut *doc_up_guard.borrow_mut(), WatcherGuard::noop()).stop();
}

#[allow(clippy::too_many_arguments)]
fn finish_pointer_drag(
    evt_opt: Option<&PointerEvent>,
    mounted_el: &Rc<RefCell<Option<oxidase::Element>>>,
    captured_pid: &Rc<RefCell<Option<i32>>>,
    doc_move_guard: &Rc<RefCell<DocumentPointerStreamGuard>>,
    doc_up_guard: &Rc<RefCell<WatcherGuard>>,
    last_drag_coords: &Rc<RefCell<Option<(f64, f64)>>>,
    mut pending_drag_point: Signal<Option<(f64, f64)>>,
    mut is_dragging: Signal<bool>,
    mut thumb_pointer_active: Signal<bool>,
    runtime: ScrollAreaRuntime,
    rels: Signal<crate::scroll_area::relationships::ScrollAreaRelationships>,
    type_sig: Signal<ScrollAreaType>,
    scroll_hide_delay_sig: Signal<u64>,
) {
    stop_drag_guards(doc_move_guard, doc_up_guard);
    let release_coords = evt_opt
        .map(|e| {
            let c = e.client_coordinates();
            (c.x, c.y)
        })
        .or_else(|| pending_drag_point.try_peek().ok().and_then(|p| *p))
        .or_else(|| *last_drag_coords.borrow());
    *last_drag_coords.borrow_mut() = None;
    if pending_drag_point.try_peek().is_ok_and(|p| p.is_some())
        && let Ok(mut pending) = pending_drag_point.try_write()
    {
        *pending = None;
    }
    let was_dragging = is_dragging.try_peek().is_ok_and(|d| *d);
    let pid = captured_pid.borrow_mut().take();
    if pid.is_some() || evt_opt.is_some() {
        try_release_pointer_capture(evt_opt, mounted_el.borrow().as_ref(), pid);
    }
    if let Ok(mut active) = thumb_pointer_active.try_write() {
        *active = false;
    }
    if !was_dragging {
        return;
    }
    restore_body_user_select();
    if let Ok(mut dragging) = is_dragging.try_write() {
        *dragging = false;
    }
    if let Some((px, py)) = release_coords
        && let Ok(r) = rels.try_peek()
        && let Some(root_rect) = get_element_client_rect(r.root_id())
    {
        let inside = px >= root_rect.x
            && px <= root_rect.x + root_rect.width
            && py >= root_rect.y
            && py <= root_rect.y + root_rect.height;
        runtime.set_pointer_inside(inside);
        runtime.set_hovering(inside);
    }
    let scroll_type = type_sig
        .try_peek()
        .map(|t| *t)
        .unwrap_or(ScrollAreaType::Auto);
    let delay = scroll_hide_delay_sig.try_peek().map(|d| *d).unwrap_or(600);
    runtime.end_drag(scroll_type, delay);
}

#[component]
pub fn ScrollAreaScrollbar(props: ScrollAreaScrollbarProps) -> Element {
    let ctx = use_context::<ScrollAreaContext>();
    let orientation = props.orientation;

    let scrollbar_id = props.id.clone().unwrap_or_else(|| {
        ctx.relationships
            .read()
            .scrollbar_id(orientation)
            .to_string()
    });
    let thumb_id_resolved = ctx.relationships.read().thumb_id(orientation).to_string();
    let viewport_id = ctx.relationships.read().viewport_id().to_string();

    use_effect(use_reactive((&scrollbar_id,), {
        let mut rels = ctx.relationships;
        move |(sid,)| {
            let cur = rels.peek().clone();
            let needs_update = match orientation {
                Orientation::Horizontal => cur.scrollbar_x_id() != sid,
                Orientation::Vertical | Orientation::Both => cur.scrollbar_y_id() != sid,
            };
            if needs_update {
                let updated = match orientation {
                    Orientation::Horizontal => cur.with_scrollbar_x_id(sid),
                    Orientation::Vertical | Orientation::Both => cur.with_scrollbar_y_id(sid),
                };
                rels.set(updated);
            }
        }
    }));

    let mounted_el = use_hook(|| Rc::new(RefCell::new(None::<oxidase::Element>)));
    let captured_pid = use_hook(|| Rc::new(RefCell::new(None::<i32>)));
    let doc_move_guard = use_hook(|| Rc::new(RefCell::new(DocumentPointerStreamGuard::noop())));
    let doc_up_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    let last_drag_coords = use_hook(|| Rc::new(RefCell::new(None::<(f64, f64)>)));
    let pending_drag_point = use_signal(|| None::<(f64, f64)>);
    let is_dragging = use_signal(|| false);
    let pointer_offset = use_signal(|| 0.0);
    let thumb_pointer_active = use_signal(|| false);

    let initial_sizes = {
        let metrics = ctx.runtime.viewport_metrics();
        let (content, viewport) = if let Some(m) = metrics.as_ref() {
            match orientation {
                Orientation::Horizontal => (m.scroll_width, m.client_width),
                Orientation::Vertical | Orientation::Both => (m.scroll_height, m.client_height),
            }
        } else {
            (0.0, 0.0)
        };
        ScrollAreaSizes::new(content, viewport, 0.0, ScrollbarPadding::default())
    };
    let sizes = use_signal(|| initial_sizes);

    use_effect({
        let mut sizes = sizes;
        let metrics_signal = ctx.runtime.viewport_metrics;
        move || {
            if let Some(metrics) = metrics_signal() {
                let (content, viewport) = match orientation {
                    Orientation::Horizontal => (metrics.scroll_width, metrics.client_width),
                    Orientation::Vertical | Orientation::Both => {
                        (metrics.scroll_height, metrics.client_height)
                    }
                };
                let current = *sizes.peek();
                if current.content != content || current.viewport != viewport {
                    sizes.set(current.with_content(content).with_viewport(viewport));
                }
            }
        }
    });

    use_effect({
        let mut runtime = ctx.runtime;
        move || match orientation {
            Orientation::Horizontal => runtime.scrollbar_x_enabled.set(true),
            Orientation::Vertical => runtime.scrollbar_y_enabled.set(true),
            Orientation::Both => {
                runtime.scrollbar_x_enabled.set(true);
                runtime.scrollbar_y_enabled.set(true);
            }
        }
    });

    let current_sizes = sizes();
    let overflowing = is_overflowing(current_sizes);
    let scroll_state = ctx.runtime.scroll_state();
    let hover_visible = ctx.runtime.hover_visible();

    let scroll_type = ctx.scroll_type();
    let dir = ctx.dir();
    let is_dragging_val = is_dragging();
    let is_visible = is_dragging_val
        || is_scrollbar_visible(scroll_type, scroll_state, hover_visible, overflowing);
    let presence = use_presence(is_visible, &scrollbar_id, true, None);
    let keep_mounted = props.force_mount || props.keep_mounted;
    let should_render = keep_mounted || presence.should_render();
    let keep_corner_active = keep_mounted || is_visible;

    let mut should_render_sig = use_signal(|| should_render);
    sync_signal(&mut should_render_sig, should_render);
    let mut keep_corner_active_sig = use_signal(|| keep_corner_active);
    sync_signal(&mut keep_corner_active_sig, keep_corner_active);
    let alive = use_hook(|| CopyValue::new(true));
    let thumb_id_sig = use_signal(|| thumb_id_resolved.clone());
    let thumb_mount_rev = use_signal(|| 0u64);

    let resize_guard_cell = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    use_effect(use_reactive(
        (&should_render, &scrollbar_id, &viewport_id),
        {
            let resize_guard_cell = Rc::clone(&resize_guard_cell);
            let mut sizes = sizes;
            let mut runtime = ctx.runtime;
            move |(rendered, sid, vid)| {
                if rendered {
                    let tid = thumb_id_sig
                        .try_peek()
                        .map(|g| g.clone())
                        .unwrap_or_default();
                    let padding = measure_scrollbar_padding(&sid, &tid, orientation);
                    if let Some(rect) = get_element_client_rect(&sid) {
                        let track_size = match orientation {
                            Orientation::Horizontal => rect.width,
                            Orientation::Vertical | Orientation::Both => rect.height,
                        };
                        let cur = *sizes.peek();
                        let next_track = if track_size > 0.0 {
                            track_size
                        } else {
                            cur.scrollbar_size
                        };
                        if cur.scrollbar_size != next_track || cur.padding != padding {
                            sizes.set(cur.with_scrollbar_size(next_track).with_padding(padding));
                        }
                        runtime.sync_corner_size(orientation, rect.width, rect.height);
                    } else if sizes.peek().padding != padding {
                        let cur = *sizes.peek();
                        sizes.set(cur.with_padding(padding));
                    }

                    {
                        let sid_shot = sid.clone();
                        let vid_shot = vid.clone();
                        let mut s = sizes;
                        let mut rt = runtime;
                        spawn(async move {
                            oxidase::frame::next_frame().await;
                            if !alive.try_read().is_ok_and(|a| *a)
                                || !should_render_sig.try_peek().is_ok_and(|r| *r)
                                || !keep_corner_active_sig.try_peek().is_ok_and(|a| *a)
                            {
                                return;
                            }
                            let tid_shot = thumb_id_sig
                                .try_peek()
                                .map(|g| g.clone())
                                .unwrap_or_default();
                            let padding =
                                measure_scrollbar_padding(&sid_shot, &tid_shot, orientation);
                            if let Some(rect) = get_element_client_rect(&sid_shot) {
                                let track_size = match orientation {
                                    Orientation::Horizontal => rect.width,
                                    Orientation::Vertical | Orientation::Both => rect.height,
                                };
                                if let Ok(cur) = s.try_peek().map(|g| *g) {
                                    let next_track = if track_size > 0.0 {
                                        track_size
                                    } else {
                                        cur.scrollbar_size
                                    };
                                    if (cur.scrollbar_size != next_track || cur.padding != padding)
                                        && let Ok(mut guard) = s.try_write()
                                    {
                                        *guard = cur
                                            .with_scrollbar_size(next_track)
                                            .with_padding(padding);
                                    }
                                }
                                rt.sync_corner_size(orientation, rect.width, rect.height);
                            } else if let Ok(cur) = s.try_peek().map(|g| *g)
                                && cur.padding != padding
                                && let Ok(mut guard) = s.try_write()
                            {
                                *guard = cur.with_padding(padding);
                            }
                            if let Some(m) = get_element_scroll_metrics(&vid_shot) {
                                let (content, viewport) = match orientation {
                                    Orientation::Horizontal => (m.scroll_width, m.client_width),
                                    Orientation::Vertical | Orientation::Both => {
                                        (m.scroll_height, m.client_height)
                                    }
                                };
                                if let Ok(cur) = s.try_peek().map(|g| *g)
                                    && (cur.content != content || cur.viewport != viewport)
                                    && let Ok(mut guard) = s.try_write()
                                {
                                    *guard = cur.with_content(content).with_viewport(viewport);
                                }
                            }
                        });
                    }

                    let sid_resize = sid.clone();
                    let mut s = sizes;
                    let mut rt = runtime;
                    let next_guard = start_resize_monitor(
                        &sid,
                        ResizeObserverBox::BorderBox,
                        move |size: ElementSize| {
                            if !alive.try_read().is_ok_and(|a| *a)
                                || !should_render_sig.try_peek().is_ok_and(|r| *r)
                                || !keep_corner_active_sig.try_peek().is_ok_and(|a| *a)
                            {
                                return;
                            }
                            let track_size = match orientation {
                                Orientation::Horizontal => size.width,
                                Orientation::Vertical | Orientation::Both => size.height,
                            };
                            let tid_resize = thumb_id_sig
                                .try_peek()
                                .map(|g| g.clone())
                                .unwrap_or_default();
                            let padding =
                                measure_scrollbar_padding(&sid_resize, &tid_resize, orientation);
                            if let Ok(cur) = s.try_peek().map(|g| *g)
                                && (cur.scrollbar_size != track_size || cur.padding != padding)
                                && let Ok(mut guard) = s.try_write()
                            {
                                *guard = cur
                                    .with_scrollbar_size(track_size)
                                    .with_padding(padding);
                            }
                            rt.sync_corner_size(orientation, size.width, size.height);
                        },
                    );
                    let prev = std::mem::replace(&mut *resize_guard_cell.borrow_mut(), next_guard);
                    prev.stop();
                } else {
                    std::mem::replace(&mut *resize_guard_cell.borrow_mut(), WatcherGuard::noop())
                        .stop();
                    runtime.sync_corner_size(orientation, 0.0, 0.0);
                }
            }
        },
    ));

    use_effect(use_reactive(
        (
            &should_render,
            &scrollbar_id,
            &thumb_id_sig(),
            &thumb_mount_rev(),
        ),
        {
            let mut sizes = sizes;
            move |(rendered, sid, tid, _rev)| {
                if !rendered {
                    return;
                }
                let padding = measure_scrollbar_padding(&sid, &tid, orientation);
                if let Ok(cur) = sizes.try_peek().map(|g| *g)
                    && cur.padding != padding
                    && let Ok(mut guard) = sizes.try_write()
                {
                    *guard = cur.with_padding(padding);
                }
            }
        },
    ));

    use_drop({
        let resize_guard = Rc::clone(&resize_guard_cell);
        let mounted_el = Rc::clone(&mounted_el);
        let captured_pid = Rc::clone(&captured_pid);
        let doc_move_guard = Rc::clone(&doc_move_guard);
        let doc_up_guard = Rc::clone(&doc_up_guard);
        let mut runtime = ctx.runtime;
        let type_sig = ctx.r#type;
        let scroll_hide_delay_sig = ctx.scroll_hide_delay;
        let mut alive = alive;
        move || {
            if let Ok(mut flag) = alive.try_write() {
                *flag = false;
            }
            std::mem::replace(&mut *resize_guard.borrow_mut(), WatcherGuard::noop()).stop();
            stop_drag_guards(&doc_move_guard, &doc_up_guard);
            if is_dragging.try_peek().is_ok_and(|d| *d) {
                let pid = captured_pid.borrow_mut().take();
                if pid.is_some() {
                    try_release_pointer_capture(None, mounted_el.borrow().as_ref(), pid);
                }
                restore_body_user_select();
                let scroll_type = type_sig
                    .try_peek()
                    .map(|t| *t)
                    .unwrap_or(ScrollAreaType::Auto);
                let delay = scroll_hide_delay_sig.try_peek().map(|d| *d).unwrap_or(600);
                runtime.end_drag(scroll_type, delay);
            }
            match orientation {
                Orientation::Horizontal => {
                    sync_signal(&mut runtime.scrollbar_x_enabled, false);
                }
                Orientation::Vertical => {
                    sync_signal(&mut runtime.scrollbar_y_enabled, false);
                }
                Orientation::Both => {
                    sync_signal(&mut runtime.scrollbar_x_enabled, false);
                    sync_signal(&mut runtime.scrollbar_y_enabled, false);
                }
            }
            runtime.sync_corner_size(orientation, 0.0, 0.0);
        }
    });

    let scrollbar_ctx = ScrollbarContext {
        orientation,
        scrollbar_id: use_signal(|| scrollbar_id.clone()),
        thumb_id: thumb_id_sig,
        thumb_mount_rev,
        sizes,
        pointer_offset,
        is_dragging,
        thumb_pointer_active,
        force_mount: keep_mounted,
    };
    use_context_provider(|| scrollbar_ctx);

    use_effect(use_reactive((&scrollbar_id,), {
        let mut sid_sig = scrollbar_ctx.scrollbar_id;
        move |(sid,)| {
            sync_signal(&mut sid_sig, sid);
        }
    }));
    use_effect(use_reactive((&thumb_id_resolved,), {
        let mut tid_sig = scrollbar_ctx.thumb_id;
        move |(tid,)| {
            sync_signal(&mut tid_sig, tid);
        }
    }));

    // Flush deferred document-stream drag coordinates once Blitz Native releases its
    // mutable BaseDocument borrow from the synchronous pointer-move capture bridge.
    use_effect({
        let sid_sig = scrollbar_ctx.scrollbar_id;
        let rels = ctx.relationships;
        let runtime = ctx.runtime;
        let dir_sig = ctx.dir;
        let threshold_sig = ctx.overflow_edge_threshold;
        let last_drag_coords = Rc::clone(&last_drag_coords);
        move || {
            let Some((x, y)) = pending_drag_point() else {
                return;
            };
            if !is_dragging.try_peek().is_ok_and(|d| *d) {
                return;
            }
            if *last_drag_coords.borrow() == Some((x, y)) {
                return;
            }
            let sid = sid_sig.peek().clone();
            let vid = rels.peek().viewport_id().to_string();
            let offset = *pointer_offset.peek();
            let dir = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
            let threshold = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
            if apply_pointer_scroll(
                &vid,
                &sid,
                x,
                y,
                offset,
                orientation,
                dir,
                threshold,
                sizes,
                runtime,
            ) {
                *last_drag_coords.borrow_mut() = Some((x, y));
            }
        }
    });

    if !should_render {
        return rsx! {};
    }

    let thumb_size = get_thumb_size(current_sizes);
    let thumb_vars = format_scroll_area_thumb_css_vars(orientation, thumb_size);
    let base_style = match orientation {
        Orientation::Vertical | Orientation::Both => format!(
            "position: absolute; top: 0; bottom: var(--scroll-area-corner-height, var(--monoxus-scroll-area-corner-height, var(--radix-scroll-area-corner-height, 0px))); right: {}; left: {}; touch-action: none; user-select: none; {thumb_vars} --monoxus-scroll-area-thumb-height: {thumb_size}px; --radix-scroll-area-thumb-height: {thumb_size}px;",
            if dir == Direction::Ltr { "0" } else { "auto" },
            if dir == Direction::Rtl { "0" } else { "auto" },
        ),
        Orientation::Horizontal => format!(
            "position: absolute; bottom: 0; left: {}; right: {}; touch-action: none; user-select: none; {thumb_vars} --monoxus-scroll-area-thumb-width: {thumb_size}px; --radix-scroll-area-thumb-width: {thumb_size}px;",
            if dir == Direction::Rtl {
                "var(--scroll-area-corner-width, var(--monoxus-scroll-area-corner-width, var(--radix-scroll-area-corner-width, 0px)))"
            } else {
                "0"
            },
            if dir == Direction::Ltr {
                "var(--scroll-area-corner-width, var(--monoxus-scroll-area-corner-width, var(--radix-scroll-area-corner-width, 0px)))"
            } else {
                "0"
            },
        ),
    };
    let hovering = ctx.runtime.hovering();
    let axis_scrolling = match orientation {
        Orientation::Horizontal => ctx.runtime.scrolling_x(),
        Orientation::Vertical => ctx.runtime.scrolling_y(),
        Orientation::Both => ctx.runtime.is_scrolling(),
    };
    let overflow_edges = ctx.runtime.overflow_edges();
    let scrollbar_attrs =
        ScrollAreaScrollbarAttributes::new(&scrollbar_id, orientation, &viewport_id)
            .with_visible(is_visible)
            .with_hovering(hovering)
            .with_scrolling(axis_scrolling)
            .with_overflow_edges(overflow_edges);

    let mut base = Vec::with_capacity(28);
    base.push(Attribute::new(
        "id",
        scrollbar_attrs.id().to_string(),
        None,
        false,
    ));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new("role", scrollbar_attrs.role(), None, false));
    base.push(Attribute::new(
        "aria-orientation",
        scrollbar_attrs.aria_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-controls",
        scrollbar_attrs.aria_controls().to_string(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        scrollbar_attrs.data_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-state",
        scrollbar_attrs.data_state(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-monoxus-scroll-area-scrollbar",
        "",
        None,
        false,
    ));
    if let Some(val) = scrollbar_attrs.data_hovering() {
        base.push(Attribute::new("data-hovering", val, None, false));
    }
    if let Some(val) = scrollbar_attrs.data_scrolling() {
        base.push(Attribute::new("data-scrolling", val, None, false));
    }
    if let Some(val) = scrollbar_attrs.data_has_overflow_x() {
        base.push(Attribute::new("data-has-overflow-x", val, None, false));
    }
    if let Some(val) = scrollbar_attrs.data_has_overflow_y() {
        base.push(Attribute::new("data-has-overflow-y", val, None, false));
    }
    if let Some(val) = scrollbar_attrs.data_overflow_x_start() {
        base.push(Attribute::new("data-overflow-x-start", val, None, false));
    }
    if let Some(val) = scrollbar_attrs.data_overflow_x_end() {
        base.push(Attribute::new("data-overflow-x-end", val, None, false));
    }
    if let Some(val) = scrollbar_attrs.data_overflow_y_start() {
        base.push(Attribute::new("data-overflow-y-start", val, None, false));
    }
    if let Some(val) = scrollbar_attrs.data_overflow_y_end() {
        base.push(Attribute::new("data-overflow-y-end", val, None, false));
    }
    base.push(Attribute::new(
        "onmousedown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                evt.prevent_default();
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerenter",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new({
                let mut runtime = ctx.runtime;
                let type_sig = ctx.r#type;
                move |_: Event<PlatformEventData>| {
                    if type_sig
                        .try_peek()
                        .is_ok_and(|t| *t == ScrollAreaType::Scroll)
                    {
                        let next = transition_scroll_state(
                            runtime.scroll_state(),
                            ScrollAreaStateEvent::PointerEnter,
                        );
                        runtime.scroll_state.set(next);
                    }
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerleave",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new({
                let mut runtime = ctx.runtime;
                let type_sig = ctx.r#type;
                move |_: Event<PlatformEventData>| {
                    if type_sig
                        .try_peek()
                        .is_ok_and(|t| *t == ScrollAreaType::Scroll)
                    {
                        let next = transition_scroll_state(
                            runtime.scroll_state(),
                            ScrollAreaStateEvent::PointerLeave,
                        );
                        runtime.scroll_state.set(next);
                    }
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerdown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new({
                let mounted_el = Rc::clone(&mounted_el);
                let captured_pid = Rc::clone(&captured_pid);
                let doc_move_guard = Rc::clone(&doc_move_guard);
                let doc_up_guard = Rc::clone(&doc_up_guard);
                let last_drag_coords = Rc::clone(&last_drag_coords);
                let mut pending_drag_point = pending_drag_point;
                let mut is_dragging = is_dragging;
                let mut pointer_offset = pointer_offset;
                let mut thumb_pointer_active = thumb_pointer_active;
                let runtime = ctx.runtime;
                let sid = scrollbar_id.clone();
                let rels = ctx.relationships;
                let dir_sig = ctx.dir;
                let threshold_sig = ctx.overflow_edge_threshold;
                let type_sig = ctx.r#type;
                let scroll_hide_delay_sig = ctx.scroll_hide_delay;

                move |evt: Event<PlatformEventData>| {
                    let evt: PointerEvent = evt.map(|d| PointerData::from(d));
                    if evt.pointer_type() == "mouse"
                        && evt
                            .trigger_button()
                            .is_some_and(|b| b != dioxus::html::input_data::MouseButton::Primary)
                    {
                        return;
                    }
                    let pid = try_set_pointer_capture(&evt.data(), mounted_el.borrow().as_ref());
                    *captured_pid.borrow_mut() = pid;
                    if !is_dragging.try_peek().is_ok_and(|d| *d) {
                        set_body_user_select_none();
                        is_dragging.set(true);
                        runtime.begin_drag();
                    }
                    *last_drag_coords.borrow_mut() = None;
                    if pending_drag_point.try_peek().is_ok_and(|p| p.is_some())
                        && let Ok(mut pending) = pending_drag_point.try_write()
                    {
                        *pending = None;
                    }

                    // Install document-level pointer stream + pointerup fallback so dragging
                    // outside the scrollbar track works smoothly on Blitz Native as well as Web.
                    stop_drag_guards(&doc_move_guard, &doc_up_guard);
                    let sid_move = sid.clone();
                    let last_coords_move = Rc::clone(&last_drag_coords);
                    let mut pending_move = pending_drag_point;
                    let next_move_guard = start_document_pointer_stream(move |pt| {
                        if !is_dragging.try_peek().is_ok_and(|d| *d) {
                            return;
                        }
                        if *last_coords_move.borrow() == Some((pt.x, pt.y)) {
                            return;
                        }
                        let vid = rels.peek().viewport_id().to_string();
                        let offset = *pointer_offset.peek();
                        let dir = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
                        let threshold = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
                        if apply_pointer_scroll(
                            &vid,
                            &sid_move,
                            pt.x,
                            pt.y,
                            offset,
                            orientation,
                            dir,
                            threshold,
                            sizes,
                            runtime,
                        ) {
                            *last_coords_move.borrow_mut() = Some((pt.x, pt.y));
                        } else if let Ok(mut pending) = pending_move.try_write() {
                            *pending = Some((pt.x, pt.y));
                        }
                    });
                    *doc_move_guard.borrow_mut() = next_move_guard;

                    let mounted_el_up = Rc::clone(&mounted_el);
                    let captured_pid_up = Rc::clone(&captured_pid);
                    let doc_move_up = Rc::clone(&doc_move_guard);
                    let doc_up_up = Rc::clone(&doc_up_guard);
                    let last_coords_up = Rc::clone(&last_drag_coords);
                    let next_up_guard = start_document_pointer_up_observer(move || {
                        finish_pointer_drag(
                            None,
                            &mounted_el_up,
                            &captured_pid_up,
                            &doc_move_up,
                            &doc_up_up,
                            &last_coords_up,
                            pending_drag_point,
                            is_dragging,
                            thumb_pointer_active,
                            runtime,
                            rels,
                            type_sig,
                            scroll_hide_delay_sig,
                        );
                    });
                    *doc_up_guard.borrow_mut() = next_up_guard;

                    // If the thumb itself was clicked, do not jump track
                    if *thumb_pointer_active.peek() {
                        thumb_pointer_active.set(false);
                        return;
                    }

                    pointer_offset.set(0.0);
                    let coords = evt.client_coordinates();
                    let vid = rels.peek().viewport_id().to_string();
                    let dir = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
                    let threshold = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
                    if apply_pointer_scroll(
                        &vid,
                        &sid,
                        coords.x,
                        coords.y,
                        0.0,
                        orientation,
                        dir,
                        threshold,
                        sizes,
                        runtime,
                    ) {
                        *last_drag_coords.borrow_mut() = Some((coords.x, coords.y));
                    }
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointermove",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new({
                let sid = scrollbar_id.clone();
                let rels = ctx.relationships;
                let runtime = ctx.runtime;
                let dir_sig = ctx.dir;
                let threshold_sig = ctx.overflow_edge_threshold;
                let last_drag_coords = Rc::clone(&last_drag_coords);

                move |evt: Event<PlatformEventData>| {
                    if !*is_dragging.peek() {
                        return;
                    }
                    let evt: PointerEvent = evt.map(|d| PointerData::from(d));
                    let coords = evt.client_coordinates();
                    if *last_drag_coords.borrow() == Some((coords.x, coords.y)) {
                        return;
                    }
                    let vid = rels.peek().viewport_id().to_string();
                    let offset = *pointer_offset.peek();
                    let dir = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
                    let threshold = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
                    if apply_pointer_scroll(
                        &vid,
                        &sid,
                        coords.x,
                        coords.y,
                        offset,
                        orientation,
                        dir,
                        threshold,
                        sizes,
                        runtime,
                    ) {
                        *last_drag_coords.borrow_mut() = Some((coords.x, coords.y));
                    }
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerup",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new({
                let mounted_el = Rc::clone(&mounted_el);
                let captured_pid = Rc::clone(&captured_pid);
                let doc_move_guard = Rc::clone(&doc_move_guard);
                let doc_up_guard = Rc::clone(&doc_up_guard);
                let last_drag_coords = Rc::clone(&last_drag_coords);
                let runtime = ctx.runtime;
                let rels = ctx.relationships;
                let type_sig = ctx.r#type;
                let scroll_hide_delay_sig = ctx.scroll_hide_delay;
                move |evt: Event<PlatformEventData>| {
                    let evt: PointerEvent = evt.map(|d| PointerData::from(d));
                    finish_pointer_drag(
                        Some(&evt),
                        &mounted_el,
                        &captured_pid,
                        &doc_move_guard,
                        &doc_up_guard,
                        &last_drag_coords,
                        pending_drag_point,
                        is_dragging,
                        thumb_pointer_active,
                        runtime,
                        rels,
                        type_sig,
                        scroll_hide_delay_sig,
                    );
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onlostpointercapture",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new({
                let mounted_el = Rc::clone(&mounted_el);
                let captured_pid = Rc::clone(&captured_pid);
                let doc_move_guard = Rc::clone(&doc_move_guard);
                let doc_up_guard = Rc::clone(&doc_up_guard);
                let last_drag_coords = Rc::clone(&last_drag_coords);
                let runtime = ctx.runtime;
                let rels = ctx.relationships;
                let type_sig = ctx.r#type;
                let scroll_hide_delay_sig = ctx.scroll_hide_delay;
                move |evt: Event<PlatformEventData>| {
                    let evt: PointerEvent = evt.map(|d| PointerData::from(d));
                    finish_pointer_drag(
                        Some(&evt),
                        &mounted_el,
                        &captured_pid,
                        &doc_move_guard,
                        &doc_up_guard,
                        &last_drag_coords,
                        pending_drag_point,
                        is_dragging,
                        thumb_pointer_active,
                        runtime,
                        rels,
                        type_sig,
                        scroll_hide_delay_sig,
                    );
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointercancel",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new({
                let mounted_el = Rc::clone(&mounted_el);
                let captured_pid = Rc::clone(&captured_pid);
                let doc_move_guard = Rc::clone(&doc_move_guard);
                let doc_up_guard = Rc::clone(&doc_up_guard);
                let last_drag_coords = Rc::clone(&last_drag_coords);
                let runtime = ctx.runtime;
                let rels = ctx.relationships;
                let type_sig = ctx.r#type;
                let scroll_hide_delay_sig = ctx.scroll_hide_delay;
                move |evt: Event<PlatformEventData>| {
                    let evt: PointerEvent = evt.map(|d| PointerData::from(d));
                    finish_pointer_drag(
                        Some(&evt),
                        &mounted_el,
                        &captured_pid,
                        &doc_move_guard,
                        &doc_up_guard,
                        &last_drag_coords,
                        pending_drag_point,
                        is_dragging,
                        thumb_pointer_active,
                        runtime,
                        rels,
                        type_sig,
                        scroll_hide_delay_sig,
                    );
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onwheel",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new({
                let rels = ctx.relationships;
                let mut runtime = ctx.runtime;
                let dir_sig = ctx.dir;
                let threshold_sig = ctx.overflow_edge_threshold;
                move |evt: Event<PlatformEventData>| {
                    let evt: WheelEvent = evt.map(|d| WheelData::from(d));
                    let vid = rels.peek().viewport_id().to_string();
                    let delta = evt.delta();
                    let (dx, dy) = match delta {
                        WheelDelta::Pixels(p) => (p.x, p.y),
                        WheelDelta::Lines(l) => (l.x * 16.0, l.y * 16.0),
                        WheelDelta::Pages(pg) => (pg.x * 100.0, pg.y * 100.0),
                    };
                    let dir_val = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
                    let threshold_val = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
                    let within_bounds =
                        forward_wheel_to_viewport_with_dir(&vid, dx, dy, orientation, dir_val);
                    if let Some(m) = get_element_scroll_metrics(&vid) {
                        runtime.viewport_metrics.set(Some(m));
                        runtime.sync_overflow_from_metrics(&vid, m, dir_val, threshold_val);
                        if within_bounds {
                            runtime.trigger_scrolling(
                                orientation == Orientation::Horizontal,
                                orientation != Orientation::Horizontal,
                                DEFAULT_SCROLLING_TIMEOUT_MS,
                            );
                        }
                    }
                    if within_bounds {
                        evt.prevent_default();
                    }
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new({
                let mounted_el = Rc::clone(&mounted_el);
                let sid = scrollbar_id;
                let tid_sig = thumb_id_sig;
                let mut sizes = sizes;
                move |evt: Event<PlatformEventData>| {
                    let evt: MountedEvent = evt.map(|d| MountedData::from(d));
                    *mounted_el.borrow_mut() = Some(oxidase::Element::from_mounted(evt.data()));
                    let tid = tid_sig
                        .try_peek()
                        .map(|g| g.clone())
                        .unwrap_or_default();
                    let padding = measure_scrollbar_padding(&sid, &tid, orientation);
                    if let Ok(cur) = sizes.try_peek().map(|g| *g)
                        && cur.padding != padding
                        && let Ok(mut guard) = sizes.try_write()
                    {
                        *guard = cur.with_padding(padding);
                    }
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "ontransitionend",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                presence.finish_active_exit();
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onanimationend",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                presence.finish_active_exit();
            })
            .erase(),
        ),
        None,
        false,
    ));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
