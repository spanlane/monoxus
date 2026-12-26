use std::rc::Rc;

use ui_sdk::foundation::overlay::floating::Size;
pub use monoxus_core::foundation::overlay::animating::{
    PopupAutoResizeHandle, PopupViewportRenderState, compute_activation_direction_with_host,
    use_popup_auto_resize_with_host, use_popup_viewport_with_host,
    use_trigger_switch_transition_with_host,
};
pub use ui_sdk::foundation::overlay::viewport::*;

use crate::foundation::{
    browser::{get_element_client_rect, get_element_offset_rect, measure_with_style_overrides},
    host::dom_host,
    overlay::FloatingHandle,
};

/// Computes the CSS `data-activation-direction` token string (`"left"`, `"right"`,
/// `"up"`, `"down"`, or `"right down"` etc.) between two DOM trigger elements using
/// `ui_sdk`'s `5px` tolerance.
pub fn compute_dom_activation_direction(
    prev_trigger_id: &str,
    next_trigger_id: &str,
) -> Option<String> {
    if prev_trigger_id.is_empty()
        || next_trigger_id.is_empty()
        || prev_trigger_id == next_trigger_id
    {
        return None;
    }
    let prev = get_element_client_rect(prev_trigger_id)
        .map(|r| {
            (
                r.x as f32 + r.width as f32 / 2.0,
                r.y as f32 + r.height as f32 / 2.0,
            )
        })
        .or_else(|| {
            get_element_offset_rect(prev_trigger_id)
                .map(|r| (r.x() + r.width() / 2.0, r.y() + r.height() / 2.0))
        })?;
    let next = get_element_client_rect(next_trigger_id)
        .map(|r| {
            (
                r.x as f32 + r.width as f32 / 2.0,
                r.y as f32 + r.height as f32 / 2.0,
            )
        })
        .or_else(|| {
            get_element_offset_rect(next_trigger_id)
                .map(|r| (r.x() + r.width() / 2.0, r.y() + r.height() / 2.0))
        })?;
    compute_activation_direction_from_centers(prev.0, prev.1, next.0, next.1)
}

/// Measures `popup_id`'s unconstrained natural border-box size by temporarily clearing
/// self-referential `--popup-*` / `--positioner-*` / `--available-*` locks, `position`,
/// `transform`, `scale`, and hiding `[data-previous]` in one atomic layout pass.
pub fn measure_popup_unconstrained(
    popup_id: &str,
    positioner_id: Option<&str>,
    previous_id: Option<&str>,
    current_id: Option<&str>,
) -> Option<Size> {
    if popup_id.is_empty() {
        return None;
    }
    const POPUP_OVERRIDES: &[(&str, Option<&str>)] = &[
        ("--popup-width", Some("auto")),
        ("--popup-height", Some("auto")),
        ("position", Some("static")),
        ("transform", Some("none")),
        ("scale", Some("1")),
    ];
    const POSITIONER_OVERRIDES: &[(&str, Option<&str>)] = &[
        ("--available-width", Some("max-content")),
        ("--available-height", Some("max-content")),
        ("--positioner-width", Some("max-content")),
        ("--positioner-height", Some("max-content")),
    ];
    const PREVIOUS_OVERRIDES: &[(&str, Option<&str>)] = &[("display", Some("none"))];
    const CURRENT_OVERRIDES: &[(&str, Option<&str>)] = &[
        ("animation", Some("none")),
        ("transition", Some("none")),
    ];

    type StyleOverrideEntry<'a> = (&'a str, &'a [(&'a str, Option<&'a str>)]);
    let mut overrides: Vec<StyleOverrideEntry<'_>> = Vec::with_capacity(4);
    overrides.push((popup_id, POPUP_OVERRIDES));
    if let Some(pos_id) = positioner_id.filter(|id| !id.is_empty() && *id != popup_id) {
        overrides.push((pos_id, POSITIONER_OVERRIDES));
    }
    if let Some(prev_id) = previous_id.filter(|id| !id.is_empty()) {
        overrides.push((prev_id, PREVIOUS_OVERRIDES));
    }
    if let Some(cur_id) = current_id.filter(|id| !id.is_empty()) {
        overrides.push((cur_id, CURRENT_OVERRIDES));
    }

    let (w, h) = measure_with_style_overrides(popup_id, &overrides)?;
    if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 {
        Some(Size::new(w as f32, h as f32))
    } else {
        None
    }
}

/// Shared popup auto-resize hook driven by `(is_open, is_present, content_key, popup_id, positioner_id)`.
#[allow(clippy::too_many_arguments)]
pub fn use_popup_auto_resize(
    is_open: bool,
    is_present: bool,
    content_key: String,
    popup_id: String,
    positioner_id: Option<String>,
    previous_id: Option<String>,
    current_id: Option<String>,
    floating: Option<FloatingHandle>,
) -> PopupAutoResizeHandle {
    use_popup_auto_resize_with_host(
        dom_host(),
        is_open,
        is_present,
        content_key,
        popup_id,
        positioner_id,
        previous_id,
        current_id,
        floating,
    )
}

/// Shared cross-host viewport snapshot & directional transition hook.
pub fn use_popup_viewport(
    viewport_id: &str,
    is_open: bool,
    is_present: bool,
    content_key: String,
    previous_size_hint: Option<Size>,
) -> PopupViewportRenderState {
    use_popup_viewport_with_host(
        dom_host(),
        viewport_id,
        is_open,
        is_present,
        content_key,
        previous_size_hint,
    )
}

/// Shared trigger-switch `data-instant="trigger-change"` coordinator for `Popover` and `Menu`.
pub fn use_trigger_switch_transition(
    is_open: bool,
    active_trigger_id: String,
    positioner_id: String,
    on_clear_instant: Rc<dyn Fn()>,
    on_restore_trigger_change: Rc<dyn Fn()>,
) {
    use_trigger_switch_transition_with_host(
        dom_host(),
        is_open,
        active_trigger_id,
        positioner_id,
        on_clear_instant,
        on_restore_trigger_change,
    )
}
