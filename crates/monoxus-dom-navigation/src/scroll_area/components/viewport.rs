use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    browser::{
        ElementSize, ResizeObserverBox, WatcherGuard, get_element_scroll_metrics,
        start_element_scroll_monitor, start_resize_monitor,
    },
    compose::{collect_user_attrs, merge_props, push_event_handler},
    shared::Direction,
};

use super::{
    super::{
        attrs::{ScrollAreaContentAttributes, ScrollAreaViewportAttributes},
        types::{DEFAULT_SCROLLING_TIMEOUT_MS, ScrollAreaType},
    },
    ScrollAreaContext,
};

#[derive(Clone, PartialEq, Props)]
pub struct ScrollAreaViewportProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub nonce: Option<String>,
    #[props(default)]
    pub disable_implicit_content_element: Option<bool>,
    #[props(default)]
    pub on_scroll: Option<EventHandler<ScrollEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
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

#[component]
pub fn ScrollAreaViewport(props: ScrollAreaViewportProps) -> Element {
    let ctx = use_context::<ScrollAreaContext>();
    let viewport_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.relationships.read().viewport_id().to_string());

    let scrollbar_x_enabled = ctx.runtime.scrollbar_x_enabled();
    let scrollbar_y_enabled = ctx.runtime.scrollbar_y_enabled();
    let dir = ctx.dir();
    let threshold = ctx.overflow_edge_threshold();
    let is_scrolling = ctx.runtime.is_scrolling();
    let overflow_edges = ctx.runtime.overflow_edges();
    let has_measured_overflow = ctx.runtime.has_measured_overflow();

    let base_style = format!(
        "scrollbar-width: none; -ms-overflow-style: none; -webkit-overflow-scrolling: touch; display: flex; flex-direction: column; align-items: stretch; overflow-x: {}; overflow-y: {};",
        if scrollbar_x_enabled {
            "scroll"
        } else {
            "hidden"
        },
        if scrollbar_y_enabled {
            "scroll"
        } else {
            "hidden"
        },
    );

    let mut viewport_attrs = ScrollAreaViewportAttributes::new(&viewport_id)
        .with_scrolling(is_scrolling)
        .with_overflow_edges(overflow_edges);
    if has_measured_overflow {
        viewport_attrs = viewport_attrs
            .with_has_overflow(overflow_edges.has_overflow_x, overflow_edges.has_overflow_y);
    }

    use_effect(use_reactive((&viewport_id,), {
        let mut rels = ctx.relationships;
        move |(vid,)| {
            if rels.peek().viewport_id() != vid {
                let updated = rels.peek().clone().with_viewport_id(vid);
                rels.set(updated);
            }
        }
    }));

    let resize_guard_cell = use_hook(|| Rc::new(std::cell::RefCell::new(WatcherGuard::noop())));
    let scroll_guard_cell = use_hook(|| Rc::new(std::cell::RefCell::new(WatcherGuard::noop())));
    let prev_scroll_pos = use_hook(|| Rc::new(Cell::new(None::<(f64, f64)>)));
    let mut mounted_rev = use_signal(|| 0u64);

    use_effect(use_reactive((&viewport_id, &mounted_rev()), {
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        let mut runtime = ctx.runtime;
        let dir_sig = ctx.dir;
        let threshold_sig = ctx.overflow_edge_threshold;
        move |(vid, _rev)| {
            let cur_dir = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
            let cur_threshold = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
            runtime.sync_viewport_metrics(&vid, cur_dir, cur_threshold);

            {
                let vid_shot = vid.clone();
                let mut rt = runtime;
                spawn(async move {
                    oxidase::frame::next_frame().await;
                    let d = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
                    let t = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
                    rt.sync_viewport_metrics(&vid_shot, d, t);
                });
            }

            let vid_for_cb = vid.clone();
            let mut rt = runtime;
            let next_guard = start_resize_monitor(
                &vid,
                ResizeObserverBox::BorderBox,
                move |_size: ElementSize| {
                    let d = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
                    let t = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
                    rt.sync_viewport_metrics(&vid_for_cb, d, t);
                },
            );
            let prev = std::mem::replace(&mut *resize_guard_cell.borrow_mut(), next_guard);
            prev.stop();
        }
    }));

    // Re-apply imperative --scroll-area-overflow-* CSS custom properties and re-evaluate overflow
    // edge flags whenever Dioxus patches `style` (e.g. scrollbar_{x,y}_enabled flipping) or
    // dir / overflow_edge_threshold changes.
    use_effect(use_reactive(
        (
            &viewport_id,
            &mounted_rev(),
            &scrollbar_x_enabled,
            &scrollbar_y_enabled,
            &dir,
            &threshold,
            &props.style,
        ),
        {
            let mut runtime = ctx.runtime;
            move |(vid, _rev, _sb_x, _sb_y, dir_val, threshold_val, _style)| {
                if let Some(metrics) = get_element_scroll_metrics(&vid) {
                    runtime.sync_overflow_from_metrics(&vid, metrics, dir_val, threshold_val);
                }
            }
        },
    ));

    use_effect(use_reactive((&viewport_id, &mounted_rev()), {
        let scroll_guard_cell = Rc::clone(&scroll_guard_cell);
        let prev_scroll_pos = Rc::clone(&prev_scroll_pos);
        let mut runtime = ctx.runtime;
        let type_sig = ctx.r#type;
        let dir_sig = ctx.dir;
        let threshold_sig = ctx.overflow_edge_threshold;
        let scroll_hide_delay_sig = ctx.scroll_hide_delay;

        move |(vid, _rev)| {
            let prev_scroll_pos = Rc::clone(&prev_scroll_pos);
            let vid_scroll = vid.clone();
            if let Some(m) = get_element_scroll_metrics(&vid) {
                prev_scroll_pos.set(Some((m.scroll_left, m.scroll_top)));
            }

            let next_guard = start_element_scroll_monitor(&vid, move || {
                if let Some(metrics) = get_element_scroll_metrics(&vid_scroll) {
                    let dir_val = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
                    let threshold_val = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
                    runtime.sync_overflow_from_metrics(&vid_scroll, metrics, dir_val, threshold_val);

                    let prev = prev_scroll_pos.get();
                    let (dx_changed, dy_changed) = match prev {
                        Some((px, py)) => (
                            (metrics.scroll_left - px).abs() > f64::EPSILON,
                            (metrics.scroll_top - py).abs() > f64::EPSILON,
                        ),
                        None => (
                            metrics.scroll_left.abs() > f64::EPSILON,
                            metrics.scroll_top.abs() > f64::EPSILON,
                        ),
                    };
                    prev_scroll_pos.set(Some((metrics.scroll_left, metrics.scroll_top)));
                    if dx_changed || dy_changed {
                        runtime.trigger_scrolling(
                            dx_changed,
                            dy_changed,
                            DEFAULT_SCROLLING_TIMEOUT_MS,
                        );
                    }
                }

                if type_sig
                    .try_peek()
                    .is_ok_and(|t| *t == ScrollAreaType::Scroll)
                {
                    let scroll_hide_delay =
                        scroll_hide_delay_sig.try_peek().map(|d| *d).unwrap_or(600);
                    runtime.on_viewport_scroll_mode(scroll_hide_delay);
                }
            });
            let prev = std::mem::replace(&mut *scroll_guard_cell.borrow_mut(), next_guard);
            prev.stop();
        }
    }));

    use_drop({
        let resize_guard = Rc::clone(&resize_guard_cell);
        let scroll_guard = Rc::clone(&scroll_guard_cell);
        let runtime = ctx.runtime;
        move || {
            std::mem::replace(&mut *resize_guard.borrow_mut(), WatcherGuard::noop()).stop();
            std::mem::replace(&mut *scroll_guard.borrow_mut(), WatcherGuard::noop()).stop();
            runtime.cancel_scroll_timers();
        }
    });

    let css_rules = "[data-monoxus-scroll-area-viewport]{scrollbar-width:none;-ms-overflow-style:none;-webkit-overflow-scrolling:touch;}[data-monoxus-scroll-area-viewport]::-webkit-scrollbar{display:none;}[data-radix-scroll-area-viewport]{scrollbar-width:none;-ms-overflow-style:none;-webkit-overflow-scrolling:touch;}[data-radix-scroll-area-viewport]::-webkit-scrollbar{display:none;}@supports (-webkit-backdrop-filter:none){@layer{[data-monoxus-scroll-area-content]{--scroll-area-overflow-x-start:initial;--scroll-area-overflow-x-end:initial;--scroll-area-overflow-y-start:initial;--scroll-area-overflow-y-end:initial;}}}";

    let children = if props.disable_implicit_content_element.unwrap_or(true) {
        rsx! { {props.children} }
    } else {
        rsx! {
            ScrollAreaContent { {props.children} }
        }
    };

    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new(
        "id",
        viewport_attrs.id().to_string(),
        None,
        false,
    ));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new(
        "tabindex",
        viewport_attrs.tabindex().to_string(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-monoxus-scroll-area-viewport",
        "",
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-radix-scroll-area-viewport",
        "",
        None,
        false,
    ));
    if let Some(val) = viewport_attrs.data_scrolling() {
        base.push(Attribute::new("data-scrolling", val, None, false));
    }
    if let Some(val) = viewport_attrs.data_has_overflow_x() {
        base.push(Attribute::new("data-has-overflow-x", val, None, false));
    }
    if let Some(val) = viewport_attrs.data_has_overflow_y() {
        base.push(Attribute::new("data-has-overflow-y", val, None, false));
    }
    if let Some(val) = viewport_attrs.data_overflow_x_start() {
        base.push(Attribute::new("data-overflow-x-start", val, None, false));
    }
    if let Some(val) = viewport_attrs.data_overflow_x_end() {
        base.push(Attribute::new("data-overflow-x-end", val, None, false));
    }
    if let Some(val) = viewport_attrs.data_overflow_y_start() {
        base.push(Attribute::new("data-overflow-y-start", val, None, false));
    }
    if let Some(val) = viewport_attrs.data_overflow_y_end() {
        base.push(Attribute::new("data-overflow-y-end", val, None, false));
    }
    base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                mounted_rev += 1;
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onscroll", props.on_scroll);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        let rendered_child = child.call(merged);
        return rsx! {
            style {
                nonce: props.nonce.as_deref(),
                "{css_rules}"
            }
            {rendered_child}
        };
    }

    rsx! {
        style {
            nonce: props.nonce.as_deref(),
            "{css_rules}"
        }
        div {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct ScrollAreaContentProps {
    #[props(default, into)]
    pub id: Option<String>,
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

#[component]
pub fn ScrollAreaContent(props: ScrollAreaContentProps) -> Element {
    let ctx = use_context::<ScrollAreaContext>();
    let content_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.relationships.read().content_id().to_string());
    let vid = ctx.relationships.read().viewport_id().to_string();

    use_effect(use_reactive((&content_id,), {
        let mut rels = ctx.relationships;
        move |(cid,)| {
            if rels.peek().content_id() != cid {
                let updated = rels.peek().clone().with_content_id(cid);
                rels.set(updated);
            }
        }
    }));

    let base_style = if ctx.runtime.scrollbar_x_enabled() {
        "display: flex; flex-direction: column; flex-grow: 1; min-width: fit-content;"
    } else {
        "display: flex; flex-direction: column; flex-grow: 1;"
    };

    let is_scrolling = ctx.runtime.is_scrolling();
    let overflow_edges = ctx.runtime.overflow_edges();
    let content_attrs = ScrollAreaContentAttributes::new(&content_id)
        .with_scrolling(is_scrolling)
        .with_overflow_edges(overflow_edges);
    let resize_guard_cell = use_hook(|| Rc::new(std::cell::RefCell::new(WatcherGuard::noop())));

    use_effect(use_reactive((&content_id, &vid), {
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        let runtime = ctx.runtime;
        let dir_sig = ctx.dir;
        let threshold_sig = ctx.overflow_edge_threshold;
        move |(cid, vid_target)| {
            let vid_for_cb = vid_target.clone();
            let mut rt = runtime;
            let next_guard = start_resize_monitor(
                &cid,
                ResizeObserverBox::BorderBox,
                move |_content_size: ElementSize| {
                    let d = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
                    let t = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
                    rt.sync_viewport_metrics(&vid_for_cb, d, t);
                },
            );
            let prev = std::mem::replace(&mut *resize_guard_cell.borrow_mut(), next_guard);
            prev.stop();
        }
    }));

    // Deferred content resize check for Auto mode on Blitz Native
    use_effect({
        let rels = ctx.relationships;
        let runtime = ctx.runtime;
        let dir_sig = ctx.dir;
        let threshold_sig = ctx.overflow_edge_threshold;
        move || {
            let vid_c = rels.peek().viewport_id().to_string();
            let mut rt = runtime;
            spawn(async move {
                oxidase::frame::next_frame().await;
                let d = dir_sig.try_peek().map(|d| *d).unwrap_or(Direction::Ltr);
                let t = threshold_sig.try_peek().map(|t| *t).unwrap_or_default();
                rt.sync_viewport_metrics(&vid_c, d, t);
            });
        }
    });

    use_drop({
        let resize_guard = Rc::clone(&resize_guard_cell);
        move || {
            std::mem::replace(&mut *resize_guard.borrow_mut(), WatcherGuard::noop()).stop();
        }
    });

    let mut base = Vec::with_capacity(12);
    base.push(Attribute::new(
        "id",
        content_attrs.id().to_string(),
        None,
        false,
    ));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new("role", content_attrs.role(), None, false));
    base.push(Attribute::new(
        "data-monoxus-scroll-area-content",
        "",
        None,
        false,
    ));
    if let Some(val) = content_attrs.data_scrolling() {
        base.push(Attribute::new("data-scrolling", val, None, false));
    }
    if let Some(val) = content_attrs.data_has_overflow_x() {
        base.push(Attribute::new("data-has-overflow-x", val, None, false));
    }
    if let Some(val) = content_attrs.data_has_overflow_y() {
        base.push(Attribute::new("data-has-overflow-y", val, None, false));
    }
    if let Some(val) = content_attrs.data_overflow_x_start() {
        base.push(Attribute::new("data-overflow-x-start", val, None, false));
    }
    if let Some(val) = content_attrs.data_overflow_x_end() {
        base.push(Attribute::new("data-overflow-x-end", val, None, false));
    }
    if let Some(val) = content_attrs.data_overflow_y_start() {
        base.push(Attribute::new("data-overflow-y-start", val, None, false));
    }
    if let Some(val) = content_attrs.data_overflow_y_end() {
        base.push(Attribute::new("data-overflow-y-end", val, None, false));
    }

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
