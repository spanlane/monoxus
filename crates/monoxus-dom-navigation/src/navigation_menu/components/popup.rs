use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    browser::get_element_offset_rect,
    compose::{collect_user_attrs, join_styles, merge_props, push_attr_opt, push_event_handler},
    overlay::{PortalTeleportedSignal, use_watcher_slot},
};

use super::{
    super::{
        runtime::{NavigationMenuContext, format_css_vars, start_offset_resize_observer},
        types::NavigationMenuPopupSize,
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
    let portal_teleported_ctx = try_use_context::<PortalTeleportedSignal>();

    // Single-owner sizing trigger (`RC-4.3`): only begin a transition when `active_content_id`
    // matches the registered content ID for `active_value`, after any enclosing portal has
    // completed DOM teleportation (`PortalTeleportedSignal`), deduplicated via `last_sized_key`.
    // Reading `PortalTeleportedSignal` directly inside `use_effect` subscribes the effect itself
    // without an extra component re-render round-trip once teleport completes.
    let ctx_for_sizing = ctx.clone();
    let floating_for_sizing = pos_ctx.floating;
    use_effect(use_reactive(
        (&open, &active_value, &active_content_id),
        move |(is_open, val, cid_opt)| {
            let is_teleported = portal_teleported_ctx.is_none_or(|sig| *sig.0.read());
            if !is_open || !is_teleported {
                return;
            }
            let Some(cid) = cid_opt else {
                return;
            };
            if ctx_for_sizing.try_begin_popup_size_transition_for_key(&val, &cid) {
                let _ = floating_for_sizing.recalculate_sync();
            }
        },
    ));

    // Observe `popup_id` strictly to record `last_observed_popup_size` (matching Base UI
    // `prevSizeRef`) without ever starting or restarting sizing transitions mid-animation.
    let ctx_for_resize = ctx.clone();
    let pid_for_resize = popup_id.clone();
    use_effect(use_reactive((&open, &pid_for_resize), move |(is_open, pid)| {
        resize_guard.clear();
        if !is_open {
            return;
        }
        let ctx_cb = ctx_for_resize.clone();
        let pid_cb = pid.clone();
        resize_guard.replace(start_offset_resize_observer(&pid, move || {
            if !ctx_cb.is_alive() {
                return;
            }
            if let Some(rect) = get_element_offset_rect(&pid_cb) {
                let sz = NavigationMenuPopupSize::new(rect.width() as f64, rect.height() as f64);
                if sz.is_positive() {
                    let mut obs_slot = ctx_cb.last_observed_popup_size;
                    let _ = obs_slot.try_write().map(|mut w| *w = Some(sz));
                }
            }
        }));
    }));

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

    let mut base = Vec::with_capacity(11);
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
