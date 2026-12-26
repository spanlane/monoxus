use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::foundation::{
    browser::{restore_body_user_select, set_body_user_select_none},
    host::dom_host,
};

pub use monoxus_core::slider::{
    SliderContext, SliderFieldState, SliderRuntime, f64_vec_bits_eq, find_closest_thumb,
    sanitize_slider_values, try_use_slider_context, try_use_slider_field_state,
    use_slider_context, use_slider_runtime_with_host,
};

use super::{
    relationships::SliderRelationships,
    state::SliderDefinition,
    types::{Direction, SliderValue},
};

/// Starts a DOM pointer drag on `thumb_idx`, disabling body text selection if started.
pub(crate) fn start_dom_drag(runtime: &mut SliderRuntime, thumb_idx: usize) {
    if runtime.start_drag(thumb_idx) {
        set_body_user_select_none();
    }
}

/// Ends a DOM pointer drag, restoring body text selection if a drag was active.
pub(crate) fn end_dom_drag(runtime: &mut SliderRuntime) {
    if runtime.end_drag() {
        restore_body_user_select();
    }
}

/// Initializes and binds the reactive slider runtime hook using the DOM host.
pub fn use_slider_runtime(
    def: SliderDefinition,
    rels: SliderRelationships,
    value: Option<SliderValue>,
    default_value: Option<SliderValue>,
    dir: Option<Direction>,
    on_value_change: Option<EventHandler<SliderValue>>,
    on_value_commit: Option<EventHandler<SliderValue>>,
) -> SliderRuntime {
    use_slider_runtime_with_details(
        def,
        rels,
        value,
        default_value,
        dir,
        on_value_change,
        None,
        on_value_commit,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_slider_runtime_with_details(
    def: SliderDefinition,
    rels: SliderRelationships,
    value: Option<SliderValue>,
    default_value: Option<SliderValue>,
    dir: Option<Direction>,
    on_value_change: Option<EventHandler<SliderValue>>,
    on_value_change_details: Option<EventHandler<ChangeEvent<SliderValue>>>,
    on_value_commit: Option<EventHandler<SliderValue>>,
    on_value_committed: Option<EventHandler<SliderValue>>,
) -> SliderRuntime {
    let runtime = use_slider_runtime_with_host(
        def,
        rels,
        value,
        default_value,
        dir,
        on_value_change,
        on_value_change_details,
        on_value_commit,
        on_value_committed,
        dom_host(),
    );

    let is_dragging = runtime.is_dragging;
    use_drop(move || {
        if is_dragging.try_peek().is_ok_and(|d| *d) {
            restore_body_user_select();
        }
    });

    runtime
}
