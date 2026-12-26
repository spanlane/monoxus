use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_bool_data_attr},
    overlay::{FloatingArrowSpec, compute_arrow_inline_style, render_floating_arrow},
    shared::use_stable_id,
};
use crate::menu::{
    MenuActivePortalSurface, MenuPart, MenuRootContext, MenuSurfaceContext,
};

use super::positioner::MenuPositionerContext;

#[derive(Props, Clone, PartialEq)]
pub struct MenuArrowProps {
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

/// Optional floating arrow element anchored relative to the trigger / cursor.
#[component]
pub fn MenuArrow(props: MenuArrowProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let positioner_ctx = try_consume_context::<MenuPositionerContext>();
    let surface = try_use_context::<MenuSurfaceContext>()
        .map(|ctx| ctx.surface)
        .or_else(|| try_use_context::<MenuActivePortalSurface>().map(|s| s.0))
        .unwrap_or_else(|| root.root_surface.clone());
    let arrow_id = use_stable_id(props.id.map(Into::into)).into_owned();

    surface.register_arrow_id(&arrow_id);

    {
        let drop_surface = surface.clone();
        let drop_id = arrow_id.clone();
        use_drop(move || {
            drop_surface.unregister_arrow_id(&drop_id);
        });
    }

    let is_open = (surface.open)();
    let data_state = if is_open { "open" } else { "closed" };
    let part_attr = MenuPart::Arrow.static_data_attr_name(root.variant);

    // Canonical Base UI path: inside `MenuPositioner`, render a single `<div aria-hidden="true">`
    // directly with `position: absolute; left/top`, `data-open`/`data-closed`/`data-side`/`data-align`/
    // `data-uncentered`, and `{children}` so SVG/CSS arrows render cleanly.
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
        base.push(Attribute::new(part_attr, "", None, false));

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

    // Compat path: outside `MenuPositioner` (`MenuContent` / `MenuSubContent`).
    let placement = surface.placement();
    let side = placement
        .as_ref()
        .map(|p| p.side())
        .unwrap_or_else(|| *surface.side.read());
    let align = placement
        .as_ref()
        .map(|p| p.align())
        .unwrap_or_else(|| *surface.align.read());
    let arrow = placement.as_ref().map(|p| *p.arrow());
    let uncentered = arrow.is_some_and(|a| a.uncentered());
    let arrow_padding = *surface.arrow_padding.read();

    if let Some(child) = props.child {
        if arrow.is_some_and(|pos| pos.hidden()) {
            return rsx! {};
        }
        let pos_style = compute_arrow_inline_style(
            side,
            arrow.map(|pos| (pos.x(), pos.y())),
            props.width,
            props.height,
            arrow_padding,
            false,
        );
        let mut base = Vec::with_capacity(10);
        base.push(Attribute::new("id", arrow_id, None, false));
        base.push(Attribute::new("style", pos_style, None, false));
        base.push(Attribute::new("data-state", data_state, None, false));
        push_bool_data_attr(&mut base, "data-open", is_open);
        push_bool_data_attr(&mut base, "data-closed", !is_open);
        base.push(Attribute::new("data-side", side.as_str(), None, false));
        base.push(Attribute::new("data-align", align.as_str(), None, false));
        push_bool_data_attr(&mut base, "data-uncentered", uncentered);
        base.push(Attribute::new("aria-hidden", "true", None, false));
        base.push(Attribute::new(part_attr, "", None, false));
        let user = collect_user_attrs(props.class, props.style, props.attributes);
        let merged = merge_props(base, user);
        return child.call(merged);
    }

    let mut compat_attrs = props.attributes;
    if is_open {
        compat_attrs.push(Attribute::new("data-open", "", None, false));
    } else {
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
        arrow,
        width: props.width,
        height: props.height,
        arrow_padding,
        edge_offset: false,
        class: props.class,
        style: props.style,
        part_attr: Some(part_attr),
        attributes: compat_attrs,
        children: props.children,
    })
}
