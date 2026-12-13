use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::foundation::{
    host::dom_host,
    shared::{Direction, Orientation},
};

pub use monoxus_core::pagination::{
    PaginationContext, PaginationRuntime, try_use_pagination_context, use_pagination_context,
    use_pagination_runtime_with_host,
};

#[allow(clippy::too_many_arguments)]
pub fn use_pagination_runtime(
    count: usize,
    per_page: usize,
    sibling_count: usize,
    page: Option<usize>,
    default_page: usize,
    on_page_change: Option<EventHandler<usize>>,
    loop_focus: bool,
    orientation: Orientation,
    dir: Direction,
    aria_label: String,
    scope_id: String,
    root_dom_id: String,
) -> PaginationRuntime {
    use_pagination_runtime_with_host(
        count,
        per_page,
        sibling_count,
        page,
        default_page,
        on_page_change,
        None,
        loop_focus,
        orientation,
        dir,
        aria_label,
        scope_id,
        root_dom_id,
        dom_host(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_pagination_runtime_with_details(
    count: usize,
    per_page: usize,
    sibling_count: usize,
    page: Option<usize>,
    default_page: usize,
    on_page_change: Option<EventHandler<usize>>,
    on_page_change_details: Option<EventHandler<ChangeEvent<usize>>>,
    loop_focus: bool,
    orientation: Orientation,
    dir: Direction,
    aria_label: String,
    scope_id: String,
    root_dom_id: String,
) -> PaginationRuntime {
    use_pagination_runtime_with_host(
        count,
        per_page,
        sibling_count,
        page,
        default_page,
        on_page_change,
        on_page_change_details,
        loop_focus,
        orientation,
        dir,
        aria_label,
        scope_id,
        root_dom_id,
        dom_host(),
    )
}
