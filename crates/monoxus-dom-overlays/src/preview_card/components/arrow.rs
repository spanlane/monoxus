use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_bool_data_attr},
    overlay::{
        FloatingArrowSpec, PlacementAlign, PlacementSide, compute_arrow_inline_style,
        render_floating_arrow,
    },
};
use crate::preview_card::components::{
    PreviewCardRootContext, positioner::PreviewCardPositionerContext,
};

#[derive(Clone, PartialEq, Props)]
pub struct PreviewCardArrowProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = 10.0)]
    pub width: f32,
    #[props(default = 5.0)]
    pub height: f32,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn PreviewCardArrow(props: PreviewCardArrowProps) -> Element {
    let ctx = use_context::<PreviewCardRootContext>();
    let positioner_ctx = try_consume_context::<PreviewCardPositionerContext>();
    let runtime = ctx.runtime.read().clone();
    let arrow = runtime.arrow();
    let arrow_id = props.id.unwrap_or_else(|| arrow.id().to_string());

    let latest_aid = use_hook(|| Rc::new(RefCell::new(arrow_id.clone())));
    {
        let mut prev = latest_aid.borrow_mut();
        if *prev != arrow_id {
            runtime.unregister_arrow_id(&prev);
            *prev = arrow_id.clone();
        }
    }
    runtime.register_arrow_id(&arrow_id);
    let aid_for_drop = Rc::clone(&latest_aid);
    let rt_for_drop = runtime.clone();
    use_drop(move || {
        let current = aid_for_drop.borrow().clone();
        rt_for_drop.unregister_arrow_id(&current);
    });

    let data_state = match arrow.data_state().as_str() {
        "open" => "open",
        _ => "closed",
    };
    let is_open = arrow.data_open();
    let is_closed = arrow.data_closed();

    // Canonical Base UI path: inside `PreviewCardPositioner`, render a single `<div aria-hidden="true">`
    // directly with `position: absolute; left/top`, `data-open`/`data-closed`/`data-side`/`data-align`/
    // `data-uncentered`, and `{children}` so CSS `::before` rotated diamond arrows render cleanly.
    if let Some(pos_ctx) = positioner_ctx {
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

        let mut base = Vec::with_capacity(11);
        base.push(Attribute::new("id", arrow_id, None, false));
        base.push(Attribute::new("aria-hidden", "true", None, false));
        base.push(Attribute::new("style", pos_style, None, false));
        base.push(Attribute::new("data-state", data_state, None, false));
        push_bool_data_attr(&mut base, "data-open", is_open);
        push_bool_data_attr(&mut base, "data-closed", is_closed);
        base.push(Attribute::new("data-side", side.as_str(), None, false));
        base.push(Attribute::new("data-align", align.as_str(), None, false));
        push_bool_data_attr(&mut base, "data-uncentered", uncentered);
        base.push(Attribute::new(
            "data-monoxus-preview-card-arrow",
            "",
            None,
            false,
        ));

        let user = collect_user_attrs(props.class, props.style, props.attributes);
        let merged = merge_props(base, user);

        if let Some(child) = props.child {
            return child.call(merged);
        }

        return rsx! {
            div {
                ..merged,
                {props.children}
            }
        };
    }

    let placement = runtime.placement();
    let side = placement
        .as_ref()
        .map(|p| p.side())
        .unwrap_or_else(|| match arrow.data_side() {
            "top" => PlacementSide::Top,
            "right" => PlacementSide::Right,
            "left" => PlacementSide::Left,
            _ => PlacementSide::Bottom,
        });
    let align = placement
        .as_ref()
        .map(|p| p.align())
        .unwrap_or_else(|| match arrow.data_align() {
            "start" => PlacementAlign::Start,
            "end" => PlacementAlign::End,
            _ => PlacementAlign::Center,
        });
    let arrow_pos = placement.as_ref().map(|p| *p.arrow());
    let uncentered = arrow_pos.is_some_and(|a| a.uncentered());
    let arrow_padding = runtime.effective_arrow_padding();

    if let Some(child) = props.child {
        if arrow_pos.is_some_and(|pos| pos.hidden()) {
            return rsx! {};
        }
        let pos_style = compute_arrow_inline_style(
            side,
            arrow_pos.map(|pos| (pos.x(), pos.y())),
            props.width,
            props.height,
            arrow_padding,
            true,
        );
        let mut base = Vec::with_capacity(10);
        base.push(Attribute::new("id", arrow_id, None, false));
        base.push(Attribute::new("style", pos_style, None, false));
        base.push(Attribute::new("data-state", data_state, None, false));
        push_bool_data_attr(&mut base, "data-open", is_open);
        push_bool_data_attr(&mut base, "data-closed", is_closed);
        base.push(Attribute::new("data-side", side.as_str(), None, false));
        base.push(Attribute::new("data-align", align.as_str(), None, false));
        push_bool_data_attr(&mut base, "data-uncentered", uncentered);
        base.push(Attribute::new("aria-hidden", "true", None, false));
        base.push(Attribute::new(
            "data-monoxus-preview-card-arrow",
            "",
            None,
            false,
        ));
        let user = collect_user_attrs(props.class, props.style, props.attributes);
        let merged = merge_props(base, user);
        return child.call(merged);
    }

    let mut compat_attrs = props.attributes;
    if is_open {
        compat_attrs.push(Attribute::new("data-open", "", None, false));
    } else if is_closed {
        compat_attrs.push(Attribute::new("data-closed", "", None, false));
    }
    if uncentered {
        compat_attrs.push(Attribute::new("data-uncentered", "", None, false));
    }

    render_floating_arrow(FloatingArrowSpec {
        id: arrow_id,
        side,
        align,
        data_state,
        arrow: arrow_pos,
        width: props.width,
        height: props.height,
        arrow_padding,
        edge_offset: true,
        class: props.class,
        style: props.style,
        part_attr: Some("data-monoxus-preview-card-arrow"),
        attributes: compat_attrs,
        children: props.children,
    })
}
