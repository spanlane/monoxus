use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{
    collect_user_attrs, merge_props, push_attr_opt, push_event_handler,
};
use crate::toast::attrs::ToastArrowAttrs;

use super::positioner::ToastPositionerContext;

#[derive(Clone, PartialEq, Props)]
pub struct ToastArrowProps {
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
    pub children: Option<Element>,
}

/// Decorative `<div aria-hidden="true">` arrow positioned against the toast anchor inside
/// [`crate::toast::ToastPositioner`].
#[component]
pub fn ToastArrow(props: ToastArrowProps) -> Element {
    let pos_ctx = use_context::<ToastPositionerContext>();

    let arrow_id = props
        .id
        .clone()
        .unwrap_or_else(|| format!("{}-arrow", pos_ctx.positioner_id.read()));

    let latest_aid = use_hook(|| Rc::new(RefCell::new(arrow_id.clone())));
    {
        let mut prev = latest_aid.borrow_mut();
        if *prev != arrow_id {
            pos_ctx.unregister_arrow(&prev);
            *prev = arrow_id.clone();
        }
    }
    pos_ctx.register_arrow(&arrow_id);

    let aid_for_drop = Rc::clone(&latest_aid);
    use_drop(move || {
        let current = aid_for_drop.borrow().clone();
        pos_ctx.unregister_arrow(&current);
    });

    let side = *pos_ctx.side.read();
    let align = *pos_ctx.align.read();
    let arrow_x = *pos_ctx.arrow_x.read();
    let arrow_y = *pos_ctx.arrow_y.read();
    let uncentered = *pos_ctx.arrow_uncentered.read();

    let arrow_attrs = ToastArrowAttrs::new(side, align, arrow_x, arrow_y, uncentered);

    let on_internal_mounted = EventHandler::new(move |_: MountedEvent| {
        if *pos_ctx.is_anchored.peek() {
            pos_ctx.floating.refresh();
        }
    });

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", arrow_id, None, false));
    base.push(Attribute::new(
        "aria-hidden",
        arrow_attrs.aria_hidden,
        None,
        false,
    ));
    push_attr_opt(
        &mut base,
        "style",
        (!arrow_attrs.style.is_empty()).then_some(arrow_attrs.style),
    );
    base.push(Attribute::new(
        "data-side",
        arrow_attrs.data_side,
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-align",
        arrow_attrs.data_align,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-uncentered", arrow_attrs.data_uncentered);
    push_event_handler::<MountedData>(&mut base, "onmounted", Some(on_internal_mounted));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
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
