use std::ops::{Deref, DerefMut};

use ui_sdk::command::state::compute_container_scroll_delta_with_insets;

use monoxus_dom_foundation::foundation::browser::{
    click_element_by_id, get_element_client_rect, get_element_computed_scroll_padding,
    get_element_scroll_metrics, measure_element_scale_y, set_element_scroll_position,
    spawn_root_task,
};

pub use monoxus_core::command::{
    CommandCoreContext, CommandFilterCallback, CommandGroupContext, CommandHostAdapter,
    CommandStateBag, command_nav_modifiers, translate_command_nav_key,
};

struct DomCommandHost;

impl CommandHostAdapter for DomCommandHost {
    fn scroll_selected_into_view(
        &self,
        list_id: &str,
        viewport_id: &str,
        item_id: &str,
        heading_id: Option<&str>,
    ) {
        scroll_item_within_container(list_id, viewport_id, item_id, heading_id);
    }

    fn activate_link_item(&self, item_id: &str) -> bool {
        click_element_by_id(item_id)
    }
}

static DOM_COMMAND_HOST: DomCommandHost = DomCommandHost;

#[derive(Clone, Copy)]
pub struct CommandContext {
    core: CommandCoreContext,
}

impl CommandContext {
    pub const fn new(bag: CommandStateBag) -> Self {
        Self {
            core: CommandCoreContext::new(bag, &DOM_COMMAND_HOST),
        }
    }
}

impl Deref for CommandContext {
    type Target = CommandCoreContext;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DerefMut for CommandContext {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.core
    }
}

fn is_vertically_scrollable(element_id: &str) -> bool {
    get_element_scroll_metrics(element_id)
        .is_some_and(|m| m.client_height > 0.0 && m.scroll_height > m.client_height + 0.5)
}

fn resolve_command_scroll_container<'a>(list_id: &'a str, viewport_id: &'a str) -> Option<&'a str> {
    if is_vertically_scrollable(list_id) {
        return Some(list_id);
    }
    if is_vertically_scrollable(viewport_id) {
        return Some(viewport_id);
    }
    if get_element_client_rect(list_id).is_some_and(|r| r.height > 0.0) {
        return Some(list_id);
    }
    if get_element_client_rect(viewport_id).is_some_and(|r| r.height > 0.0) {
        return Some(viewport_id);
    }
    None
}

fn try_scroll_item_within_container(
    list_id: &str,
    viewport_id: &str,
    item_id: &str,
    heading_id: Option<&str>,
) -> bool {
    let Some(container_id) = resolve_command_scroll_container(list_id, viewport_id) else {
        return false;
    };
    let Some(container_rect) = get_element_client_rect(container_id) else {
        return false;
    };
    let Some(item_rect) = get_element_client_rect(item_id) else {
        return false;
    };
    let heading_rect = heading_id.and_then(get_element_client_rect);
    let scale_y = measure_element_scale_y(container_id, container_rect.height);
    let metrics = get_element_scroll_metrics(container_id).unwrap_or_default();
    let sp = get_element_computed_scroll_padding(container_id).unwrap_or_default();

    let Some(delta_y) = compute_container_scroll_delta_with_insets(
        container_rect.top() / scale_y,
        container_rect.bottom() / scale_y,
        container_rect.height / scale_y,
        item_rect.top() / scale_y,
        item_rect.bottom() / scale_y,
        item_rect.height / scale_y,
        heading_rect.map(|r| r.top() / scale_y),
        heading_rect.map(|r| r.height / scale_y),
        sp.top,
        sp.bottom,
    ) else {
        return false;
    };

    if delta_y != 0.0 {
        set_element_scroll_position(
            container_id,
            metrics.scroll_left,
            (metrics.scroll_top + delta_y).max(0.0),
        );
    }
    true
}

pub(crate) fn scroll_item_within_container(
    list_id: &str,
    viewport_id: &str,
    item_id: &str,
    heading_id: Option<&str>,
) {
    let list_id = list_id.to_owned();
    let viewport_id = viewport_id.to_owned();
    let item_id = item_id.to_owned();
    let heading_id = heading_id.map(str::to_owned);
    spawn_root_task(async move {
        for attempt in 0..3 {
            if try_scroll_item_within_container(
                &list_id,
                &viewport_id,
                &item_id,
                heading_id.as_deref(),
            ) {
                break;
            }
            if attempt < 2 {
                let _ = oxidase::frame::next_frame().await;
            }
        }
    });
}
