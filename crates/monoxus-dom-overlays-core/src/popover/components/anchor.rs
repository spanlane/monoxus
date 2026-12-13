use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{collect_user_attrs, merge_props, push_event_handler};
use crate::popover::components::PopoverContext;

#[derive(Props, Clone, PartialEq)]
pub struct PopoverAnchorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn PopoverAnchor(props: PopoverAnchorProps) -> Element {
    let PopoverAnchorProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let ctx = use_context::<PopoverContext>();
    let runtime = ctx.runtime.read().clone();
    let anchor = runtime.anchor();
    let anchor_id = id.unwrap_or_else(|| anchor.id().to_string());

    let latest_aid = use_hook(|| Rc::new(RefCell::new(anchor_id.clone())));
    {
        let mut prev = latest_aid.borrow_mut();
        if *prev != anchor_id {
            runtime.unregister_anchor_id(&prev);
            *prev = anchor_id.clone();
        }
    }
    runtime.register_anchor_id(&anchor_id);

    let aid_for_drop = Rc::clone(&latest_aid);
    let rt_for_drop = runtime.clone();
    use_drop(move || {
        let current_aid = aid_for_drop.borrow().clone();
        rt_for_drop.unregister_anchor_id(&current_aid);
        rt_for_drop.clear_anchor_handle();
    });

    let mut mount_cb = runtime.mount_anchor();

    let mut base = Vec::with_capacity(2);
    base.push(Attribute::new("id", anchor_id, None, false));
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| mount_cb(evt))),
    );

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}
