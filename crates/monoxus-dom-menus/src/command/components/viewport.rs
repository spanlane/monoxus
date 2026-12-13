use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    browser::{ResizeObserverBox, WatcherGuard, start_resize_monitor},
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    state::sync_signal,
};

use super::super::{
    attrs::{CommandViewportAttrs, merge_flex_column_style},
    runtime::CommandContext,
};

#[derive(Clone, PartialEq, Props)]
pub struct CommandViewportProps {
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

#[component]
pub fn CommandViewport(props: CommandViewportProps) -> Element {
    let mut ctx = use_context::<CommandContext>();
    let resolved_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.relationships.peek().viewport_id());
    sync_signal(&mut ctx.viewport_id, resolved_id.clone());

    // Observe border-box size passively via pooled `ResizeObserver` so mounting
    // `CommandViewport` never mutates styles or forces synchronous layout reflows.
    let guard_cell = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    use_effect(use_reactive((&resolved_id,), {
        let guard_cell = Rc::clone(&guard_cell);
        let mut list_height = ctx.list_height;
        move |(id,)| {
            let next_guard =
                start_resize_monitor(&id, ResizeObserverBox::BorderBox, move |new_size| {
                    if new_size.height <= 0.0 {
                        return;
                    }
                    let next_height = Some(new_size.height);
                    if list_height.try_peek().is_ok_and(|cur| *cur != next_height)
                        && let Ok(mut w) = list_height.try_write()
                    {
                        *w = next_height;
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

    let attrs = CommandViewportAttrs::new(resolved_id);
    let is_grid = ctx.columns.read().is_some();
    let base_style = merge_flex_column_style(None, is_grid);

    let mut base = Vec::with_capacity(3);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new(
        "data-command-viewport",
        attrs.data_command_viewport,
        None,
        false,
    ));
    push_attr_opt(&mut base, "style", base_style);

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onmounted", props.on_mounted);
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
