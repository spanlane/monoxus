use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use oxidase::WatcherGuard;
use oxidase::dom::{ElementBoxInsets, ElementScrollPadding, ResizeObserverBox};
use ui_sdk::foundation::shared::{
    ElementScrollMetrics, ElementSize, ViewportScrollAlignment,
    compute_viewport_scroll_target_with_insets,
};

use super::floating_measure::{get_element_client_rect, measure_element_without_animation};

#[doc(hidden)]
pub async fn get_viewport_size() -> Result<[f64; 2], String> {
    let (width, height) = oxidase::window()
        .inner_size()
        .await
        .map_err(|e| e.to_string())?;
    if width > 0.0 && height > 0.0 {
        Ok([width, height])
    } else {
        Err("Viewport dimensions are unavailable or non-positive".to_string())
    }
}

#[doc(hidden)]
pub fn get_viewport_size_sync() -> Option<(f64, f64)> {
    let (width, height) = oxidase::window().inner_size_sync();
    if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
        Some((width, height))
    } else {
        None
    }
}

#[doc(hidden)]
pub fn get_root_font_size() -> f64 {
    oxidase::dom::document().root_font_size()
}

#[doc(hidden)]
#[allow(dead_code)]
pub fn scroll_element_into_view_nearest(element_id: &str) {
    let doc = oxidase::dom::document();
    if let Some(el) = doc.element_by_id(element_id) {
        let _ = el.scroll_into_view_sync_with_options(oxidase::dom::ScrollIntoViewOptions {
            behavior: oxidase::dom::ScrollBehavior::Auto,
            block: oxidase::dom::ScrollLogicalPosition::Nearest,
            inline: oxidase::dom::ScrollLogicalPosition::Nearest,
        });
    }
}

/// Retrieves the current CSSOM scroll metrics (scroll offset, scroll size, client size) of an element synchronously.
#[doc(hidden)]
#[allow(dead_code)]
pub fn get_element_scroll_metrics(element_id: &str) -> Option<ElementScrollMetrics> {
    let doc = oxidase::dom::Document::current()?;
    let el = doc.element_by_id(element_id)?;
    let scroll_left = el.scroll_x_sync().ok()?;
    let scroll_top = el.scroll_y_sync().ok()?;
    let scroll_width = el.scroll_width_sync().ok()?;
    let scroll_height = el.scroll_height_sync().ok()?;
    let client_width = el.client_width_sync().ok()?;
    let client_height = el.client_height_sync().ok()?;
    Some(ElementScrollMetrics {
        scroll_left,
        scroll_top,
        scroll_width,
        scroll_height,
        client_width,
        client_height,
    })
}

/// Sets the scroll position of an element synchronously.
/// Returns `true` when the scroll mutation succeeded on the active host.
#[doc(hidden)]
#[allow(dead_code)]
pub fn set_element_scroll_position(element_id: &str, x: f64, y: f64) -> bool {
    if let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(element_id)
    {
        return el.scroll_to_sync(x, y).is_ok();
    }
    false
}

/// Returns `true` when the active host prefers reduced motion.
#[doc(hidden)]
#[allow(dead_code)]
pub fn prefers_reduced_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|win| {
                win.match_media("(prefers-reduced-motion: reduce)")
                    .ok()
                    .flatten()
            })
            .is_some_and(|mql| mql.matches())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Scrolls the element identified by `element_id` to `(x, y)`, honoring `smooth`
/// (downgraded to `Instant` when [`prefers_reduced_motion`] is active on web).
/// Returns `true` when the target element was found and scrolled.
#[doc(hidden)]
#[allow(dead_code)]
pub fn scroll_element_to(element_id: &str, x: f64, y: f64, smooth: bool) -> bool {
    if element_id.is_empty() {
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    {
        let Some(win) = web_sys::window() else {
            return false;
        };
        let Some(doc) = win.document() else {
            return false;
        };
        let Some(el) = doc.get_element_by_id(element_id) else {
            return false;
        };
        let options = web_sys::ScrollToOptions::new();
        options.set_left(x);
        options.set_top(y);
        options.set_behavior(if smooth && !prefers_reduced_motion() {
            web_sys::ScrollBehavior::Smooth
        } else {
            web_sys::ScrollBehavior::Instant
        });
        el.scroll_to_with_scroll_to_options(&options);
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = smooth;
        set_element_scroll_position(element_id, x, y)
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native"))]
fn parse_css_px_value(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("normal") {
        return None;
    }
    let numeric = trimmed.strip_suffix("px").unwrap_or(trimmed).trim();
    numeric.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Reads resolved `(padding_top, padding_bottom, row_gap)` in logical pixels for `element_id`.
/// Returns `None` when the element is unmounted or no live layout engine is active.
#[doc(hidden)]
#[allow(dead_code)]
pub fn get_element_box_padding_and_gap(element_id: &str) -> Option<(f32, f32, f32)> {
    if element_id.is_empty() {
        return None;
    }
    #[cfg(target_arch = "wasm32")]
    {
        let win = web_sys::window()?;
        let doc = win.document()?;
        let el = doc.get_element_by_id(element_id)?;
        let style = win.get_computed_style(&el).ok().flatten()?;
        let read_prop = |primary: &str, fallback: &str| -> f32 {
            style
                .get_property_value(primary)
                .ok()
                .and_then(|v| parse_css_px_value(&v))
                .or_else(|| {
                    style
                        .get_property_value(fallback)
                        .ok()
                        .and_then(|v| parse_css_px_value(&v))
                })
                .unwrap_or(0.0)
                .max(0.0) as f32
        };
        let padding_top = read_prop("padding-top", "padding-block-start");
        let padding_bottom = read_prop("padding-bottom", "padding-block-end");
        let row_gap = read_prop("row-gap", "gap");
        Some((padding_top, padding_bottom, row_gap))
    }
    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
    {
        let doc = oxidase::dom::Document::current()?;
        let insets = doc.computed_box_insets_by_id(element_id)?;
        let padding_top = insets.padding.top.max(0.0) as f32;
        let padding_bottom = insets.padding.bottom.max(0.0) as f32;
        let base_rc = doc.base();
        let row_gap = base_rc
            .try_borrow()
            .ok()
            .and_then(|base| {
                let node_id = base.get_element_by_id(element_id)?;
                let raw = base.resolved_style_value(node_id, "row-gap");
                parse_css_px_value(&raw).or_else(|| {
                    let fallback = base.resolved_style_value(node_id, "gap");
                    fallback.split_whitespace().next().and_then(parse_css_px_value)
                })
            })
            .unwrap_or(0.0)
            .max(0.0) as f32;
        Some((padding_top, padding_bottom, row_gap))
    }
    #[cfg(all(not(target_arch = "wasm32"), not(feature = "native")))]
    {
        None
    }
}

/// Reads the resolved CSS `scroll-padding-{top,right,bottom,left}` insets (in CSS pixels)
/// for `element_id` from the active host document.
#[doc(hidden)]
#[allow(dead_code)]
pub fn get_element_computed_scroll_padding(element_id: &str) -> Option<ElementScrollPadding> {
    oxidase::dom::Document::current()?.computed_scroll_padding_by_id(element_id)
}

/// Reads the resolved CSS box model insets (`padding`, `border`, `margin` in CSS pixels)
/// for `element_id` from the active host document.
#[doc(hidden)]
#[allow(dead_code)]
pub fn get_element_computed_box_insets(element_id: &str) -> Option<ElementBoxInsets> {
    oxidase::dom::Document::current()?.computed_box_insets_by_id(element_id)
}

/// Computes the vertical CSS transform scale factor (`client_rect_height / offset_rect.height`)
/// for `element_id`, returning `1.0` when untransformed, unmeasured, or degenerate.
#[doc(hidden)]
#[allow(dead_code)]
pub fn measure_element_scale_y(element_id: &str, client_rect_height: f64) -> f64 {
    let Some(offset) = oxidase::dom::Document::current()
        .and_then(|doc| doc.element_by_id(element_id))
        .and_then(|el| el.offset_rect())
    else {
        return 1.0;
    };
    if !offset.height.is_finite() || offset.height <= 1e-4 {
        return 1.0;
    }
    let scale_y = client_rect_height / offset.height;
    if scale_y.is_finite() && scale_y > 1e-4 {
        scale_y
    } else {
        1.0
    }
}

/// Synchronously scrolls `item_id` into view within `container_id`, normalizing vertical
/// geometry by any active CSS `scale` transform and honoring CSS `scroll-padding-{top,bottom}`
/// while preserving `scroll_left`. Returns `false` when geometry is not yet measurable.
#[doc(hidden)]
#[allow(dead_code)]
pub fn try_scroll_item_in_container_viewport(
    container_id: &str,
    item_id: &str,
    alignment: ViewportScrollAlignment,
) -> bool {
    let Some(container_rect) = get_element_client_rect(container_id) else {
        return false;
    };
    let Some(item_rect) = get_element_client_rect(item_id) else {
        return false;
    };
    if container_rect.height <= 0.0 || item_rect.height <= 0.0 {
        return false;
    }
    let scale_y = measure_element_scale_y(container_id, container_rect.height);
    let metrics = get_element_scroll_metrics(container_id).unwrap_or_default();
    let sp = get_element_computed_scroll_padding(container_id).unwrap_or_default();

    if let Some(target_top) = compute_viewport_scroll_target_with_insets(
        container_rect.top() / scale_y,
        container_rect.bottom() / scale_y,
        container_rect.height / scale_y,
        metrics.scroll_top,
        item_rect.top() / scale_y,
        item_rect.bottom() / scale_y,
        item_rect.height / scale_y,
        alignment,
        sp.top,
        sp.bottom,
    ) {
        set_element_scroll_position(container_id, metrics.scroll_left, target_top);
    }
    true
}

/// Sets an inline style property on an element by ID.
#[doc(hidden)]
#[allow(dead_code)]
pub fn set_element_style_property(element_id: &str, property: &str, value: &str) {
    if let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(element_id)
    {
        let _ = el.set_style_property(property, value);
    }
}

/// Starts a scroll monitor on a specific element container, executing `on_scroll` within the Dioxus runtime context.
#[doc(hidden)]
#[allow(dead_code)]
pub fn start_element_scroll_monitor(
    element_id: &str,
    mut on_scroll: impl FnMut() + 'static,
) -> WatcherGuard {
    let live_scope = super::LiveScopeHandle::capture_current();
    oxidase::dom::observer::observe_element_scroll(element_id, move || {
        if let Some(scope) = &live_scope {
            scope.run(&mut on_scroll);
        } else {
            on_scroll();
        }
    })
    .unwrap_or_else(|_| WatcherGuard::noop())
}

/// Starts an element resize monitor with the specified box model, delegating directly to
/// `oxidase v0.4.7`'s pooled Web `ResizeObserver` and executing `on_resize` within the Dioxus runtime.
#[doc(hidden)]
#[allow(dead_code)]
pub fn start_resize_monitor(
    element_id: &str,
    box_model: ResizeObserverBox,
    mut on_resize: impl FnMut(ElementSize) + 'static,
) -> WatcherGuard {
    let live_scope = super::LiveScopeHandle::capture_current();
    oxidase::dom::observer::observe_element_resize_with_box(
        element_id,
        box_model,
        move |entry: oxidase::dom::observer::ResizeEntry| {
            let size = ElementSize {
                width: entry.content_rect.width,
                height: entry.content_rect.height,
            };
            if let Some(scope) = &live_scope {
                scope.run(|| on_resize(size));
            } else {
                on_resize(size);
            }
        },
    )
    .unwrap_or_else(|_| WatcherGuard::noop())
}

/// Reactive hook measuring an element's dimensions using the specified box model and mount revision
/// with clean `use_drop` teardown (relying directly on `oxidase v0.4.7`'s pooled `ResizeObserver`).
#[doc(hidden)]
#[allow(dead_code)]
pub fn use_element_size_with_mount(
    element_id: &str,
    box_model: ResizeObserverBox,
    mount_rev: Signal<u64>,
) -> Signal<Option<ElementSize>> {
    let element_id_str = element_id.to_string();
    let initial_size = measure_element_without_animation(&element_id_str)
        .or_else(|| {
            get_element_client_rect(&element_id_str).map(|r| ElementSize {
                width: r.width,
                height: r.height,
            })
        })
        .filter(|s| s.width > 0.0 || s.height > 0.0);
    let mut size_signal = use_signal(|| initial_size);
    let guard_cell = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    use_effect(use_reactive((&element_id_str,), {
        let guard_cell = Rc::clone(&guard_cell);
        move |(id,)| {
            let _ = mount_rev();
            if let Some(measured) = measure_element_without_animation(&id)
                .or_else(|| {
                    get_element_client_rect(&id).map(|r| ElementSize {
                        width: r.width,
                        height: r.height,
                    })
                })
                .filter(|s| s.width > 0.0 || s.height > 0.0)
                && size_signal.peek().as_ref() != Some(&measured)
            {
                size_signal.set(Some(measured));
            }
            let next_guard = start_resize_monitor(&id, box_model, move |new_size| {
                if new_size.width <= 0.0 && new_size.height <= 0.0 {
                    return;
                }
                if size_signal.peek().as_ref() != Some(&new_size) {
                    size_signal.set(Some(new_size));
                }
            });
            let prev_guard = std::mem::replace(&mut *guard_cell.borrow_mut(), next_guard);
            prev_guard.stop();
        }
    }));

    use_drop({
        let guard_cell = Rc::clone(&guard_cell);
        move || {
            let prev_guard = std::mem::replace(&mut *guard_cell.borrow_mut(), WatcherGuard::noop());
            prev_guard.stop();
        }
    });

    size_signal
}
