use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    keyboard::is_ime_composing_key,
    overlay::{PlacementAlign, PlacementSide, Point2D, use_cancellable_delay},
    shared::{Direction, Orientation, use_stable_id},
    state::{ControllableConfig, sync_signal, use_controllable_signal_config},
};
use crate::menu::{
    ActiveCorridorSubmenu, MENU_DEFAULT_SUBMENU_CLOSE_DELAY_MS,
    MENU_DEFAULT_SUBMENU_OPEN_DELAY_MS, MenuItemKind, MenuKey, MenuOpenFocusTarget, MenuPart,
    MenuRootContext, MenuSelectEvent, MenuSubContext, MenuSubRelationships,
    MenuSubTriggerAttributes, MenuSurfaceContext, MenuSurfaceRuntime, translate_menu_key,
    use_menu_surface_lifecycle,
};

use super::{
    item::{is_descendant_owning_focus, use_menu_item_registration},
    portal::MenuActivePortalSurface,
};

#[derive(Props, Clone, PartialEq)]
pub struct MenuSubmenuRootProps {
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub loop_focus: Option<bool>,
    #[props(default)]
    pub highlight_item_on_hover: Option<bool>,
    #[props(default)]
    pub orientation: Option<Orientation>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub open_delay_ms: Option<u64>,
    pub children: Element,
}

/// Nested Base UI submenu root (`close_parent_on_esc` defaults to `false` unless overridden by `MenuRoot::close_parent_on_esc`).
#[component]
pub fn MenuSubmenuRoot(props: MenuSubmenuRootProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let parent_ctx = use_context::<MenuSurfaceContext>();
    let parent_surface = parent_ctx.surface;
    let sub_token = use_stable_id(None);
    let rels = use_hook(|| MenuSubRelationships::new(root.relationships.scope().child(sub_token)));

    let open_state = use_controllable_signal_config(
        ControllableConfig::new(props.open, props.default_open)
            .with_explicit_default(props.default_open)
            .with_on_change(props.on_open_change)
            .with_on_change_details(props.on_open_change_details)
            .with_component("MenuSubmenuRoot")
            .with_prop("open"),
    );
    let open_sig = open_state.signal();

    let effective_dir = props.dir.unwrap_or_else(|| root.direction());
    let default_side = match effective_dir {
        Direction::Ltr => PlacementSide::Right,
        Direction::Rtl => PlacementSide::Left,
    };
    let loop_focus = props.loop_focus.unwrap_or_else(|| *root.loop_focus.read());
    let open_delay_ms = props
        .open_delay_ms
        .unwrap_or_else(|| *root.submenu_open_delay_ms.read());

    let surface = MenuSurfaceRuntime::new(
        rels.root_id().to_owned(),
        true,
        open_sig,
        rels.content_id().to_owned(),
        rels.wrapper_id().to_owned(),
        rels.trigger_id().to_owned(),
        default_side,
        PlacementAlign::Start,
        0.0,
        0.0,
        loop_focus,
    );

    {
        let mut cpe = surface.close_parent_on_esc;
        sync_signal(&mut cpe, false);
        let mut lf = surface.loop_focus;
        sync_signal(&mut lf, loop_focus);
        let mut dis = surface.disabled;
        sync_signal(&mut dis, props.disabled || root.is_disabled());
        let mut hioh = surface.highlight_item_on_hover;
        sync_signal(&mut hioh, props.highlight_item_on_hover);
        let mut orient = surface.orientation;
        sync_signal(&mut orient, props.orientation);
    }

    let hover_delay = use_cancellable_delay();
    let opened_by_pointer_move = use_signal(|| false);

    let sub_ctx = MenuSubContext {
        sub_id: rels.root_id().to_owned(),
        trigger_id: rels.trigger_id().to_owned(),
        content_id: rels.content_id().to_owned(),
        wrapper_id: rels.wrapper_id().to_owned(),
        open_state,
        open: open_sig,
        open_delay_ms,
        parent_surface: parent_surface.clone(),
        surface: surface.clone(),
        hover_delay,
        opened_by_pointer_move,
    };

    use_menu_surface_lifecycle(surface.clone(), root.clone());

    {
        let on_complete = props.on_open_change_complete;
        let mut prev_open = use_signal(|| open_sig.try_peek().map(|g| *g).unwrap_or(false));
        use_effect(move || {
            let now_open = open_sig();
            if *prev_open.peek() != now_open {
                prev_open.set(now_open);
                if let Some(cb) = on_complete {
                    cb.call(now_open);
                }
            }
        });
    }

    {
        let close_sub = sub_ctx.clone();
        let using_kb_sig = root.using_keyboard;
        let mut close_cb_sig = surface.on_close_submenu;
        if close_cb_sig.try_peek().is_ok_and(|cur| cur.is_none()) {
            let _ = close_cb_sig.try_write().map(|mut w| {
                *w = Some(Rc::new(move || {
                    let kb = using_kb_sig.try_read().map(|g| *g).unwrap_or(true);
                    close_sub.close_and_focus_trigger(true, kb);
                }))
            });
        }
    }

    {
        let root_reg = root.clone();
        let sub_reg = sub_ctx.clone();
        use_hook(move || {
            let sub_id = sub_reg.sub_id.clone();
            let close_ctx = sub_reg.clone();
            root_reg.register_sub_close_handler(
                sub_id,
                Rc::new(move || {
                    close_ctx.request_open(false, MenuOpenFocusTarget::None);
                }),
            );
        });
    }

    let sync_sub = sub_ctx.clone();
    let sync_parent = parent_surface.clone();
    use_effect(move || {
        let parent_open = (sync_parent.open)();
        if !parent_open && sync_sub.is_open() {
            sync_sub.request_open(false, MenuOpenFocusTarget::None);
        }
    });

    let drop_sub = sub_ctx.clone();
    let drop_root = root.clone();
    let drop_parent = parent_surface;
    dioxus::core::use_drop(move || {
        drop_sub.cancel_hover_timer();
        drop_root.unregister_sub_close_handler(&drop_sub.sub_id);
        drop_parent.unregister_child_subcontent(&drop_sub.content_id);
        if let Ok(live_cid) = drop_sub.surface.content_id.try_peek()
            && live_cid.as_str() != drop_sub.content_id.as_str()
        {
            drop_parent.unregister_child_subcontent(&live_cid);
        }
    });

    use_context_provider(|| sub_ctx);
    use_context_provider(|| MenuActivePortalSurface(surface));

    rsx! { {props.children} }
}

#[derive(Props, Clone, PartialEq)]
pub struct MenuSubmenuTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub label: Option<String>,
    #[props(default, into)]
    pub text_value: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = true)]
    pub open_on_hover: bool,
    #[props(default)]
    pub delay: Option<u64>,
    #[props(default)]
    pub close_delay: Option<u64>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_select: Option<EventHandler<MenuSelectEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Base UI submenu trigger item opening an enclosing [`MenuSubmenuRoot`] on hover (`open_on_hover` default `true`), click, or arrow key.
#[component]
pub fn MenuSubmenuTrigger(props: MenuSubmenuTriggerProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let sub = use_context::<MenuSubContext>();
    let id = props.id.unwrap_or_else(|| sub.trigger_id.clone());
    let effective_disabled = props.disabled || *sub.surface.disabled.read();
    let effective_label = props.label.or(props.text_value);

    {
        let mut aid = sub.surface.anchor_id;
        sync_signal(&mut aid, id.clone());
    }

    use_menu_item_registration(
        &sub.parent_surface,
        &id,
        effective_label,
        &props.children,
        effective_disabled,
        MenuItemKind::SubTrigger,
    );

    {
        let hover_sub = sub.clone();
        let kb_sub = sub.clone();
        sub.parent_surface.register_sub_trigger_open(
            id.clone(),
            Rc::new(move || {
                if !effective_disabled {
                    hover_sub.request_open(true, MenuOpenFocusTarget::ContentContainer);
                }
            }),
            Rc::new(move || {
                if !effective_disabled {
                    kb_sub.request_open(true, MenuOpenFocusTarget::FirstItem);
                }
            }),
        );
    }
    let drop_parent = sub.parent_surface.clone();
    let drop_id = id.clone();
    dioxus::core::use_drop(move || {
        drop_parent.unregister_sub_trigger_open(&drop_id);
    });

    let is_open = sub.is_open();
    let content_id = sub.surface.current_content_id();
    let highlighted = !effective_disabled
        && sub.parent_surface.current_highlighted_id().as_deref() == Some(id.as_str());
    let attrs = MenuSubTriggerAttributes::from_parts(
        id.clone(),
        &content_id,
        is_open,
        effective_disabled,
        highlighted,
        root.variant,
    );

    let open_delay_ms = props
        .delay
        .unwrap_or(sub.open_delay_ms.max(0))
        .min(u64::MAX);
    let _close_delay_ms = props
        .close_delay
        .unwrap_or(MENU_DEFAULT_SUBMENU_CLOSE_DELAY_MS);
    let _default_open_delay = MENU_DEFAULT_SUBMENU_OPEN_DELAY_MS;
    let open_on_hover = props.open_on_hover;

    let pm_id = id.clone();
    let pm_sub = sub.clone();
    let on_pointer_move = EventHandler::new(move |evt: PointerEvent| {
        if effective_disabled || evt.pointer_type() == "touch" || !(pm_sub.parent_surface.open)() {
            return;
        }
        let coords = evt.data().client_coordinates();
        pm_sub.parent_surface.record_pointer(coords.x, coords.y);
        if pm_sub
            .parent_surface
            .is_submenu_grace_blocking(Some(&pm_id))
        {
            return;
        }
        pm_sub.parent_surface.clear_corridor();
        if pm_sub.parent_surface.current_highlighted_id().as_deref() != Some(pm_id.as_str()) {
            pm_sub
                .parent_surface
                .highlight_item(Some(pm_id.clone()), true, false);
        }
        pm_sub
            .parent_surface
            .close_other_child_submenus(Some(&pm_sub.sub_id));

        if !open_on_hover || pm_sub.is_open() {
            return;
        }

        if open_delay_ms == 0 {
            pm_sub.request_open(true, MenuOpenFocusTarget::ContentContainer);
            return;
        }

        if pm_sub.hover_delay.is_pending() {
            return;
        }

        let timer_sub = pm_sub.clone();
        pm_sub.hover_delay.schedule(open_delay_ms, move || {
            let still_open_parent = (timer_sub.parent_surface.open)();
            if still_open_parent {
                timer_sub.request_open(true, MenuOpenFocusTarget::ContentContainer);
            }
        });
    });

    let pl_id = id.clone();
    let pl_sub = sub.clone();
    let on_pointer_leave = EventHandler::new(move |evt: PointerEvent| {
        if effective_disabled || evt.pointer_type() == "touch" || !(pl_sub.parent_surface.open)() {
            return;
        }
        pl_sub.cancel_hover_timer();
        if pl_sub.is_open() {
            let coords = evt.data().client_coordinates();
            let close_ctx = pl_sub.clone();
            pl_sub.parent_surface.start_corridor(
                ActiveCorridorSubmenu {
                    sub_id: pl_sub.sub_id.clone(),
                    trigger_id: pl_id.clone(),
                    content_id: pl_sub.surface.current_content_id(),
                    side: pl_sub.surface.resolved_side(),
                    close_sub: Rc::new(move || {
                        close_ctx.request_open(false, MenuOpenFocusTarget::None);
                    }),
                },
                Point2D::new(coords.x, coords.y),
                false,
            );
        } else if pl_sub.parent_surface.current_highlighted_id().as_deref() == Some(pl_id.as_str())
        {
            pl_sub.parent_surface.highlight_item(None, true, false);
        }
    });

    let clk_sub = sub.clone();
    let clk_on_select = props.on_select;
    let on_click = EventHandler::new(move |_evt: MouseEvent| {
        if effective_disabled {
            return;
        }
        let select_evt = MenuSelectEvent::empty();
        if let Some(cb) = clk_on_select.as_ref() {
            cb.call(select_evt.clone());
        }
        if !select_evt.is_default_prevented() {
            clk_sub.request_open(true, MenuOpenFocusTarget::ContentContainer);
        }
    });

    let kd_id = id;
    let kd_sub = sub;
    let kd_root = root.clone();
    let kd_on_select = props.on_select;
    let on_key_down = EventHandler::new(move |evt: KeyboardEvent| {
        if effective_disabled || is_ime_composing_key(&evt) || is_descendant_owning_focus(&kd_id) {
            return;
        }
        let Some(key) = translate_menu_key(&evt.key()) else {
            return;
        };
        let open_dir_key = key.is_submenu_open_key(kd_root.direction());
        let select_key = matches!(key, MenuKey::Enter)
            || (matches!(key, MenuKey::Space) && !kd_sub.parent_surface.is_typeahead_active());

        if open_dir_key || select_key {
            evt.prevent_default();
            evt.stop_propagation();
            if select_key {
                let select_evt = MenuSelectEvent::empty();
                if let Some(cb) = kd_on_select.as_ref() {
                    cb.call(select_evt.clone());
                }
                if select_evt.is_default_prevented() {
                    return;
                }
            }
            kd_sub.request_open(true, MenuOpenFocusTarget::FirstItem);
        }
    });

    let data_state_str = attrs.data_state.as_str();
    let part_attr = MenuPart::SubmenuTrigger.static_data_attr_name(root.variant);

    let data_popup_open = attrs.data_popup_open();

    let mut base = Vec::with_capacity(19);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new("role", attrs.role, None, false));
    base.push(Attribute::new("tabindex", attrs.tabindex, None, false));
    base.push(Attribute::new(
        "aria-haspopup",
        attrs.aria_haspopup,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-expanded",
        if attrs.aria_expanded { "true" } else { "false" },
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-controls", attrs.aria_controls);
    push_attr_opt(&mut base, "aria-disabled", attrs.aria_disabled);
    base.push(Attribute::new("data-state", data_state_str, None, false));
    push_attr_opt(&mut base, "data-popup-open", data_popup_open);
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    push_attr_opt(&mut base, "data-highlighted", attrs.data_highlighted);
    base.push(Attribute::new(
        "data-orientation",
        attrs.data_orientation,
        None,
        false,
    ));
    base.push(Attribute::new(part_attr, "", None, false));
    push_event_handler::<MouseData>(&mut base, "onclick", Some(on_click));
    push_event_handler::<PointerData>(&mut base, "onpointermove", Some(on_pointer_move));
    push_event_handler::<PointerData>(&mut base, "onpointerleave", Some(on_pointer_leave));
    push_event_handler::<KeyboardData>(&mut base, "onkeydown", Some(on_key_down));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    if !effective_disabled {
        push_event_handler::<MouseData>(&mut user, "onclick", props.on_click);
    }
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
