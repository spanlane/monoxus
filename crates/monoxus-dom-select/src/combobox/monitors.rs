pub use monoxus_core::combobox::ComboboxInteractOutsideEvent;
pub use monoxus_dom_foundation::foundation::shared::EscapeKeyDownEvent;

use monoxus_dom_foundation::foundation::browser::{
    get_element_client_rect, spawn_root_task, try_scroll_item_in_container_viewport,
};

use super::types::ComboboxScrollAlignment;

pub(crate) fn scroll_item_in_viewport(
    list_id: Option<&str>,
    viewport_id: &str,
    fallback_content_id: &str,
    item_id: &str,
    alignment: ComboboxScrollAlignment,
) {
    let list_id = list_id.map(str::to_owned);
    let viewport_id = viewport_id.to_owned();
    let fallback_content_id = fallback_content_id.to_owned();
    let item_id = item_id.to_owned();

    spawn_root_task(async move {
        for attempt in 0..3 {
            if try_scroll_item_in_viewport(
                list_id.as_deref(),
                &viewport_id,
                &fallback_content_id,
                &item_id,
                alignment,
            ) {
                break;
            }
            if attempt < 2 {
                let _ = oxidase::frame::next_frame().await;
            }
        }
    });
}

pub(crate) fn try_scroll_item_in_viewport(
    list_id: Option<&str>,
    viewport_id: &str,
    fallback_content_id: &str,
    item_id: &str,
    alignment: ComboboxScrollAlignment,
) -> bool {
    let container_id = if let Some(lid) = list_id.filter(|s| !s.is_empty())
        && get_element_client_rect(lid).is_some_and(|r| r.height > 0.0)
    {
        lid
    } else if get_element_client_rect(viewport_id).is_some_and(|r| r.height > 0.0) {
        viewport_id
    } else {
        fallback_content_id
    };

    try_scroll_item_in_container_viewport(
        container_id,
        item_id,
        alignment.to_viewport_alignment(),
    )
}
