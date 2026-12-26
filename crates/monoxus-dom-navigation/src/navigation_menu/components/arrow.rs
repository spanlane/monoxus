use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{
    collect_user_attrs, merge_props, push_attr_opt, push_event_handler,
};

use super::{
    super::runtime::NavigationMenuContext,
    positioner::NavigationMenuPositionerContext,
};

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuArrowProps {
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

#[component]
pub fn NavigationMenuArrow(props: NavigationMenuArrowProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let pos_ctx = use_context::<NavigationMenuPositionerContext>();

    let arrow_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.relationships.arrow_id().to_owned());

    let latest_aid = use_hook(|| Rc::new(RefCell::new(arrow_id.clone())));
    {
        let mut prev = latest_aid.borrow_mut();
        if *prev != arrow_id {
            pos_ctx.floating.unregister_arrow_id(&prev);
            *prev = arrow_id.clone();
        }
    }
    pos_ctx.floating.register_arrow_id(&arrow_id);

    let aid_for_drop = Rc::clone(&latest_aid);
    let floating_for_drop = pos_ctx.floating;
    use_drop(move || {
        let current = aid_for_drop.borrow().clone();
        floating_for_drop.unregister_arrow_id(&current);
    });

    let open = ctx.is_open();
    let side = *pos_ctx.side.read();
    let align = *pos_ctx.align.read();
    let arrow_x = *pos_ctx.arrow_x.read();
    let arrow_y = *pos_ctx.arrow_y.read();
    let uncentered = *pos_ctx.arrow_uncentered.read();

    let mut pos_style = String::from("position: absolute;");
    if let Some(x) = arrow_x {
        pos_style.push_str(&format!(" left: {x}px;"));
    }
    if let Some(y) = arrow_y {
        pos_style.push_str(&format!(" top: {y}px;"));
    }

    // Explicitly remove dropped `left`/`top` inline properties on axis flip so Dioxus Web
    // (`#5810`) does not retain stale coordinates without remounting the element or emitting
    // `left: auto;`/`top: auto;` that would override Tailwind edge classes.
    let aid_for_cleanup = arrow_id.clone();
    let has_arrow_x = arrow_x.is_some();
    let has_arrow_y = arrow_y.is_some();
    use_effect(use_reactive(
        (&aid_for_cleanup, &has_arrow_x, &has_arrow_y),
        move |(aid, has_x, has_y)| {
            if has_x && has_y {
                return;
            }
            let Some(doc) = oxidase::dom::Document::current() else {
                return;
            };
            let Some(el) = doc.element_by_id(&aid) else {
                return;
            };
            if !has_x {
                let _ = el.remove_style_property("left");
            }
            if !has_y {
                let _ = el.remove_style_property("top");
            }
        },
    ));

    let arrow_attrs = ctx.arrow_attributes(
        open,
        side,
        align,
        uncentered,
        Some(arrow_id),
        Some(&pos_style),
    );

    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new(
        "id",
        arrow_attrs.id().to_owned(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-hidden",
        arrow_attrs.aria_hidden(),
        None,
        false,
    ));
    push_attr_opt(
        &mut base,
        "style",
        (!arrow_attrs.style().is_empty()).then(|| arrow_attrs.style().to_owned()),
    );
    push_attr_opt(&mut base, "data-open", arrow_attrs.data_open());
    push_attr_opt(&mut base, "data-closed", arrow_attrs.data_closed());
    base.push(Attribute::new(
        "data-side",
        arrow_attrs.data_side(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-align",
        arrow_attrs.data_align(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-uncentered", arrow_attrs.data_uncentered());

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
