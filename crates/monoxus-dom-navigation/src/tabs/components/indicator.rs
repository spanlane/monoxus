use std::{cell::Cell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    browser::{get_element_client_rect, get_element_offset_rect, get_element_scroll_metrics},
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
};

use super::TabsContext;
use crate::tabs::types::TabsIndicatorMetrics;

#[derive(Clone, PartialEq, Props)]
pub struct TabsIndicatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

fn measure_indicator_metrics(list_id: &str, tab_id: &str) -> Option<TabsIndicatorMetrics> {
    if list_id.is_empty() || tab_id.is_empty() {
        return None;
    }

    let tab_offset = get_element_offset_rect(tab_id);
    if let (Some(tab_client), Some(list_client)) = (
        get_element_client_rect(tab_id),
        get_element_client_rect(list_id),
    ) {
        let list_offset = get_element_offset_rect(list_id);
        let scale_x = list_offset
            .filter(|o| o.width() > 0.0)
            .map(|o| (list_client.width / o.width() as f64).max(0.001))
            .unwrap_or(1.0);
        let scale_y = list_offset
            .filter(|o| o.height() > 0.0)
            .map(|o| (list_client.height / o.height() as f64).max(0.001))
            .unwrap_or(1.0);

        let scroll = get_element_scroll_metrics(list_id);
        let scroll_left = scroll.map(|s| s.scroll_left).unwrap_or(0.0);
        let scroll_top = scroll.map(|s| s.scroll_top).unwrap_or(0.0);
        let list_unscaled_w = list_client.width / scale_x;
        let list_unscaled_h = list_client.height / scale_y;
        let scroll_w = scroll
            .map(|s| s.scroll_width.max(list_unscaled_w))
            .unwrap_or(list_unscaled_w);
        let scroll_h = scroll
            .map(|s| s.scroll_height.max(list_unscaled_h))
            .unwrap_or(list_unscaled_h);

        let left = (tab_client.x - list_client.x) / scale_x + scroll_left;
        let top = (tab_client.y - list_client.y) / scale_y + scroll_top;
        let width = tab_offset
            .filter(|o| o.width() > 0.0)
            .map(|o| o.width() as f64)
            .unwrap_or_else(|| tab_client.width / scale_x);
        let height = tab_offset
            .filter(|o| o.height() > 0.0)
            .map(|o| o.height() as f64)
            .unwrap_or_else(|| tab_client.height / scale_y);

        let metrics = TabsIndicatorMetrics::new(
            left,
            scroll_w - left - width,
            top,
            scroll_h - top - height,
            width,
            height,
        );
        if metrics.is_visible() {
            return Some(metrics);
        }
    }

    if let Some(o) = tab_offset
        && o.width() > 0.0
        && o.height() > 0.0
    {
        let left = o.x() as f64;
        let top = o.y() as f64;
        let width = o.width() as f64;
        let height = o.height() as f64;
        return Some(TabsIndicatorMetrics::new(left, 0.0, top, 0.0, width, height));
    }

    None
}

#[component]
pub fn TabsIndicator(props: TabsIndicatorProps) -> Element {
    let TabsIndicatorProps {
        id,
        class,
        style,
        child,
        on_mounted,
        attributes,
        children,
    } = props;
    let ctx = use_context::<TabsContext>();
    let active_value = ctx.runtime.active_value();
    let tabs_snapshot = ctx.runtime.tabs();
    let orientation = tabs_snapshot.orientation();
    let dir = tabs_snapshot.dir();
    let list_id = ctx.runtime.list_dom_id();
    let revision = ctx.runtime.indicator_revision();
    let active_tab_id = if !active_value.is_empty() {
        ctx.runtime.trigger_element_id(&active_value)
    } else {
        String::new()
    };

    let mut metrics = use_signal(|| Option::<TabsIndicatorMetrics>::None);
    let alive = use_hook(|| Rc::new(Cell::new(true)));
    let frame_gen = use_hook(|| CopyValue::new(0_u64));
    let frame_guard = use_hook(|| CopyValue::new(Option::<oxidase::frame::FrameRequestGuard>::None));

    let alive_for_drop = Rc::clone(&alive);
    use_drop(move || {
        alive_for_drop.set(false);
        let mut g = frame_guard;
        let _ = g.try_write().map(|mut slot| slot.take());
    });

    let alive_for_effect = Rc::clone(&alive);
    use_effect(use_reactive(
        (
            &active_value,
            &active_tab_id,
            &list_id,
            &orientation,
            &dir,
            &revision,
        ),
        move |(val, tid, lid, _orient, _d, _rev)| {
            let mut gen_slot = frame_gen;
            let expected_gen = gen_slot
                .try_write()
                .map(|mut g| {
                    *g = g.wrapping_add(1);
                    *g
                })
                .unwrap_or(0);
            let mut guard_slot = frame_guard;
            let _ = guard_slot.try_write().map(|mut slot| slot.take());

            if val.is_empty() || tid.is_empty() || lid.is_empty() {
                if metrics.try_peek().is_ok_and(|cur| cur.is_some()) {
                    metrics.set(None);
                }
                return;
            }

            if let Some(measured) = measure_indicator_metrics(&lid, &tid)
                && metrics.try_peek().is_ok_and(|cur| *cur != Some(measured))
            {
                metrics.set(Some(measured));
            }

            let alive_raf = Rc::clone(&alive_for_effect);
            let runtime = dioxus::core::Runtime::try_current();
            let lid_raf = lid.clone();
            let tid_raf = tid.clone();
            if let Ok(guard) = oxidase::frame::request_next_frame(move |_| {
                let _rt_guard = runtime
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                if !alive_raf.get() {
                    return;
                }
                if frame_gen.try_read().is_ok_and(|g| *g != expected_gen) {
                    return;
                }
                if let Some(measured) = measure_indicator_metrics(&lid_raf, &tid_raf)
                    && metrics.try_peek().is_ok_and(|cur| *cur != Some(measured))
                {
                    metrics.set(Some(measured));
                }
            }) {
                let mut g = frame_guard;
                let _ = g.try_write().map(|mut slot| *slot = Some(guard));
            }
        },
    ));

    if active_value.is_empty() {
        return rsx! {};
    }

    let ind_attrs = ctx.runtime.indicator(*metrics.read());
    let ind_id = id.unwrap_or_else(|| ind_attrs.id().to_string());

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", ind_id, None, false));
    base.push(Attribute::new("role", ind_attrs.role(), None, false));
    base.push(Attribute::new(
        "data-orientation",
        ind_attrs.data_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-activation-direction",
        ind_attrs.data_activation_direction(),
        None,
        false,
    ));
    if ind_attrs.is_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }
    push_attr_opt(
        &mut base,
        "style",
        (!ind_attrs.style().is_empty()).then(|| ind_attrs.style().to_owned()),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler(&mut user, "onmounted", on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        span {
            ..merged,
            {children}
        }
    }
}
