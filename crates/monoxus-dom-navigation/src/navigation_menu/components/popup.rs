use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, join_styles, merge_props, push_attr_opt, push_event_handler},
    overlay::use_watcher_slot,
};

use super::{
    super::runtime::{
        NavigationMenuContext, format_css_vars, measure_popup_or_content_offset_size,
        start_offset_resize_observer,
    },
    positioner::NavigationMenuPositionerContext,
};

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuPopupProps {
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
    pub children: Element,
}

#[component]
pub fn NavigationMenuPopup(props: NavigationMenuPopupProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let pos_ctx = use_context::<NavigationMenuPositionerContext>();

    let popup_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.relationships.popup_id().to_owned());

    ctx.register_popup(popup_id.clone());

    let drop_ctx = ctx.clone();
    let drop_popup_id = popup_id.clone();
    use_drop(move || {
        drop_ctx.unregister_popup(&drop_popup_id);
    });

    let open = ctx.is_open();
    let active_value = ctx.current_value();
    let transition_status = ctx.popup_transition_status();
    let side = *pos_ctx.side.read();
    let align = *pos_ctx.align.read();
    let anchor_hidden = *pos_ctx.anchor_hidden.read();

    let resize_guard = use_watcher_slot();
    let active_content_id = ctx.active_content_id.read().clone();

    // Observe popup & active content resize using untransformed `offset_rect` so dynamic
    // content changes update `--positioner-*` / `--popup-*` (`GAP-02` ResizeObserver contract).
    let ctx_for_resize = ctx.clone();
    let pid_for_resize = popup_id.clone();
    use_effect(use_reactive(
        (&open, &active_value, &active_content_id),
        move |(is_open, _val, cid_opt)| {
            resize_guard.clear();
            if !is_open {
                return;
            }
            ctx_for_resize.begin_popup_size_transition(None);

            let observe_target = cid_opt.clone().unwrap_or_else(|| pid_for_resize.clone());
            let ctx_cb = ctx_for_resize.clone();
            let pid_cb = pid_for_resize.clone();
            let cid_cb = cid_opt;
            resize_guard.replace(start_offset_resize_observer(&observe_target, move || {
                if !ctx_cb.is_alive() {
                    return;
                }
                if let Some(measured) =
                    measure_popup_or_content_offset_size(&pid_cb, cid_cb.as_deref())
                {
                    let prev = ctx_cb
                        .sizing_state
                        .try_peek()
                        .ok()
                        .and_then(|s| s.last_measured_size());
                    if prev != Some(measured) {
                        ctx_cb.begin_popup_size_transition(prev);
                    }
                }
            }));
        },
    ));

    let sizing_snapshot = ctx.sizing_state.read().clone();
    let popup_vars = format_css_vars(&sizing_snapshot.popup_css_variables());
    let popup_attrs = ctx.popup_attributes(
        open,
        transition_status,
        sizing_snapshot.reopened_from_exit(),
        side,
        align,
        anchor_hidden,
        Some(popup_id),
        None,
    );

    let combined_style = join_styles([popup_attrs.style(), popup_vars.as_str()]).unwrap_or_default();

    let on_internal_mounted = {
        let ctx = ctx.clone();
        EventHandler::new(move |_: MountedEvent| {
            if ctx.is_open() {
                ctx.begin_popup_size_transition(None);
            }
        })
    };

    let mut base = Vec::with_capacity(12);
    base.push(Attribute::new(
        "id",
        popup_attrs.id().to_owned(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "tabindex",
        popup_attrs.tabindex(),
        None,
        false,
    ));
    push_attr_opt(
        &mut base,
        "style",
        (!combined_style.is_empty()).then_some(combined_style),
    );
    push_attr_opt(&mut base, "data-open", popup_attrs.data_open());
    push_attr_opt(&mut base, "data-closed", popup_attrs.data_closed());
    push_attr_opt(
        &mut base,
        "data-starting-style",
        popup_attrs.data_starting_style(),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        popup_attrs.data_ending_style(),
    );
    base.push(Attribute::new(
        "data-side",
        popup_attrs.data_side(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-align",
        popup_attrs.data_align(),
        None,
        false,
    ));
    push_attr_opt(
        &mut base,
        "data-anchor-hidden",
        popup_attrs.data_anchor_hidden(),
    );
    push_event_handler::<MountedData>(&mut base, "onmounted", Some(on_internal_mounted));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        nav {
            ..merged,
            {props.children}
        }
    }
}
