pub mod range;
pub mod root;
pub mod thumb;
pub mod thumb_label;
pub mod tick;
pub mod tick_label;
pub mod track;

pub use self::{range::*, root::*, thumb::*, thumb_label::*, tick::*, tick_label::*, track::*};

/// Normalizes a slider part's inline positioning style so every unused inset axis
/// (`left`/`right`/`top`/`bottom`) is explicitly reset to `auto` inside the un-namespaced
/// `style` attribute. When `reset_size_axes` is `true` (for `SliderRange`), the cross size axis
/// (`width`/`height`) is also explicitly set (`100%`) so dynamic `dir`/`orientation`/`inverted`
/// toggles overwrite stale properties on Web (`set_attribute.ts`) and stay intact on Blitz Native.
pub(crate) fn format_slider_positioning_style(raw: &str, reset_size_axes: bool) -> String {
    let mut position = None;
    let mut left = None;
    let mut right = None;
    let mut top = None;
    let mut bottom = None;
    let mut width = None;
    let mut height = None;
    let mut transform = None;

    for decl in raw.split(';') {
        let Some((k, v)) = decl.split_once(':') else {
            continue;
        };
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        match k.trim() {
            "position" => position = Some(val),
            "left" => left = Some(val),
            "right" => right = Some(val),
            "top" => top = Some(val),
            "bottom" => bottom = Some(val),
            "width" => width = Some(val),
            "height" => height = Some(val),
            "transform" => transform = Some(val),
            _ => {}
        }
    }

    let mut out = String::with_capacity(raw.len() + 64);
    if let Some(p) = position {
        out.push_str("position: ");
        out.push_str(p);
        out.push_str("; ");
    }
    out.push_str("left: ");
    out.push_str(left.unwrap_or("auto"));
    out.push_str("; right: ");
    out.push_str(right.unwrap_or("auto"));
    out.push_str("; top: ");
    out.push_str(top.unwrap_or("auto"));
    out.push_str("; bottom: ");
    out.push_str(bottom.unwrap_or("auto"));
    out.push(';');

    if reset_size_axes {
        out.push_str(" width: ");
        out.push_str(width.unwrap_or("100%"));
        out.push_str("; height: ");
        out.push_str(height.unwrap_or("100%"));
        out.push(';');
    } else {
        if let Some(w) = width {
            out.push_str(" width: ");
            out.push_str(w);
            out.push(';');
        }
        if let Some(h) = height {
            out.push_str(" height: ");
            out.push_str(h);
            out.push(';');
        }
    }

    if let Some(t) = transform {
        out.push_str(" transform: ");
        out.push_str(t);
        out.push(';');
    }

    out
}
