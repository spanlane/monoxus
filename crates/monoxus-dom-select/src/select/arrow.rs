use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr},
    overlay::{FloatingArrowSpec, compute_arrow_inline_style, render_floating_arrow},
    shared::use_stable_id,
};

use super::{positioner::SelectPositionerContext, types::SelectContext};

#[derive(Props, Clone, PartialEq)]
pub struct SelectArrowProps {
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
pub fn SelectArrow(props: SelectArrowProps) -> Element {
    let SelectArrowProps {
        id,
        class,
        style,
        width,
        height,
        child,
        attributes,
        children,
    } = props;
    let ctx = use_context::<SelectContext>();
    let positioner_ctx = try_consume_context::<SelectPositionerContext>();
    let arrow_id = use_stable_id(id.map(Into::into)).into_owned();

    ctx.runtime.register_arrow_id(&arrow_id);

    {
        let drop_rt = ctx.runtime.clone();
        let drop_id = arrow_id.clone();
        use_drop(move || {
            drop_rt.unregister_arrow_id(&drop_id);
        });
    }

    // Base UI `SelectArrow.tsx:23-46`: hide arrow when `alignItemWithTrigger` is active.
    let item_aligned_active = positioner_ctx
        .map(|p| *p.item_aligned_active.read())
        .unwrap_or_else(|| ctx.runtime.item_aligned_active());
    if item_aligned_active {
        return rsx! {};
    }

    let is_open = ctx.runtime.is_open();
    let data_state = if is_open { "open" } else { "closed" };

    // Canonical Base UI path inside `SelectPositioner`.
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
        push_bool_data_attr(&mut base, "data-closed", !is_open);
        base.push(Attribute::new("data-side", side.as_str(), None, false));
        base.push(Attribute::new("data-align", align.as_str(), None, false));
        push_bool_data_attr(&mut base, "data-uncentered", uncentered);
        base.push(Attribute::new("data-monoxus-select-arrow", "", None, false));

        let user = collect_user_attrs(class, style, attributes);
        let merged = merge_props(base, user);

        if let Some(child) = child {
            return child.call(merged);
        }

        return rsx! {
            div {
                ..merged,
                {children}
            }
        };
    }

    // Compat path: outside `SelectPositioner` (`SelectContent`).
    let placement = ctx.runtime.placement();
    let side = ctx.runtime.side();
    let align = ctx.runtime.align();
    let arrow_pos = placement.as_ref().map(|p| *p.arrow());
    let uncentered = arrow_pos.is_some_and(|a| a.uncentered());
    let arrow_padding = ctx.runtime.arrow_padding();

    if let Some(child) = child {
        if arrow_pos.is_some_and(|pos| pos.hidden()) {
            return rsx! {};
        }
        let pos_style = compute_arrow_inline_style(
            side,
            arrow_pos.map(|pos| (pos.x(), pos.y())),
            width,
            height,
            arrow_padding,
            false,
        );
        let mut base = Vec::with_capacity(10);
        base.push(Attribute::new("id", arrow_id, None, false));
        push_attr_opt(
            &mut base,
            "style",
            (!pos_style.is_empty()).then_some(pos_style),
        );
        base.push(Attribute::new("data-state", data_state, None, false));
        push_bool_data_attr(&mut base, "data-open", is_open);
        push_bool_data_attr(&mut base, "data-closed", !is_open);
        base.push(Attribute::new("data-side", side.as_str(), None, false));
        base.push(Attribute::new("data-align", align.as_str(), None, false));
        push_bool_data_attr(&mut base, "data-uncentered", uncentered);
        base.push(Attribute::new("aria-hidden", "true", None, false));
        base.push(Attribute::new("data-monoxus-select-arrow", "", None, false));

        let user = collect_user_attrs(class, style, attributes);
        let merged = merge_props(base, user);
        return child.call(merged);
    }

    render_floating_arrow(FloatingArrowSpec {
        id: arrow_id,
        side,
        align,
        data_state,
        arrow: arrow_pos,
        width,
        height,
        arrow_padding,
        edge_offset: false,
        class,
        style,
        part_attr: Some("data-monoxus-select-arrow"),
        attributes,
        children,
    })
}
