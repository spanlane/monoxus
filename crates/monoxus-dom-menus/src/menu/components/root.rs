use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::agent::{
    ActionDescriptor, ActionDispatch, AgentHints, AgentSurface, ComponentSnapshot, SnapshotValue,
};
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use crate::menu::{
    AnyMenuHandle, MenuActivePortalSurface, MenuHandleProp, MenuOpenFocusTarget,
    MenuRelationships, MenuRootContext, MenuSurfaceContext, MenuVariant, MenubarMenuBridge,
    runtime::{register_detached_menu_runtime, unregister_detached_menu_runtime},
    use_menu_surface_lifecycle,
};
use crate::menubar::{
    MenubarMenuEntry, MenubarMenuHandles, MenubarRuntimeContext, MenubarSingleMenuContext,
};
use monoxus_dom_foundation::agent::{
    DispatchExecResult, SurfaceMetaDefaults, cancel_current_agent_action, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    overlay::use_overlay_handle_version,
    shared::{Direction, Orientation, ScopeHandle, use_direction_context, use_stable_id},
    state::{ControllableConfig, ControllableSignal, sync_signal, use_controllable_signal_config},
};

#[derive(Props, Clone, PartialEq)]
pub struct MenuRootProps {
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
    #[props(default = true)]
    pub modal: bool,
    #[props(default = false)]
    pub dismiss_on_window_blur: bool,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default)]
    pub submenu_open_delay_ms: Option<u64>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub orientation: Option<Orientation>,
    #[props(default = true)]
    pub highlight_item_on_hover: bool,
    #[props(default)]
    pub close_parent_on_esc: Option<bool>,
    #[props(default)]
    pub on_item_highlighted: Option<EventHandler<Option<String>>>,
    #[props(default, into)]
    pub trigger_id: Option<String>,
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default, into)]
    pub handle: MenuHandleProp,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[allow(clippy::too_many_arguments)]
fn use_menu_handle_attachment(
    handle: Option<AnyMenuHandle>,
    root_id: String,
    is_open: bool,
    trigger_id: Option<String>,
    default_trigger_id: Option<String>,
    open_state: ControllableSignal<bool>,
    root: &MenuRootContext,
) {
    let mut attached: CopyValue<Option<(AnyMenuHandle, String)>> =
        use_hook(|| CopyValue::new(None));
    let mut applied_default_trigger: CopyValue<bool> = use_hook(|| CopyValue::new(false));

    let needs_rebind = {
        let current = attached.try_read().ok().and_then(|g| g.clone());
        match (&current, &handle) {
            (Some((prev_h, prev_id)), Some(next_h)) => prev_h != next_h || prev_id != &root_id,
            (Some(_), None) | (None, Some(_)) => true,
            (None, None) => false,
        }
    };

    if needs_rebind {
        if let Some((prev_h, prev_id)) = attached.try_write().ok().and_then(|mut g| g.take()) {
            unregister_detached_menu_runtime(&prev_h, &prev_id);
            prev_h.set_root_popup_id(&prev_id, None);
            prev_h.detach_root(&prev_id);
        }
        if let Some(ref next_h) = handle {
            register_detached_menu_runtime(next_h.clone(), root_id.clone(), root.clone());
            let reader_ctl = open_state;
            let reader_ctl_for_setter = open_state;
            let setter_ctl = open_state;
            let root_for_setter = root.clone();
            let handle_for_setter = next_h.clone();
            next_h.attach_root(
                root_id.clone(),
                Rc::new(move || reader_ctl.try_peek_cloned().unwrap_or(false)),
                Rc::new(move |next_open| {
                    let already_open = reader_ctl_for_setter.try_peek_cloned().unwrap_or(false);
                    if next_open && handle_for_setter.take_pending_trigger_open() {
                        root_for_setter.mark_trigger_open();
                    }
                    let ctx =
                        ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic);
                    if next_open && already_open {
                        setter_ctl.set_by_with_context(next_open, ctx, |_, _| false);
                    } else {
                        setter_ctl.set_with_context(next_open, ctx);
                    }
                }),
            );
            next_h.set_root_popup_id(&root_id, Some(root.root_surface.current_content_id()));
            attached.set(Some((next_h.clone(), root_id.clone())));
        }
    }

    if let Some(ref tid) = trigger_id
        && !tid.is_empty()
    {
        if let Some(ref h) = handle
            && h.active_trigger_id().as_deref() != Some(tid.as_str())
        {
            h.activate_trigger(tid, false);
        }
        root.activate_inline_trigger(tid);
    } else if !applied_default_trigger.try_read().map(|g| *g).unwrap_or(false) {
        if let Ok(mut w) = applied_default_trigger.try_write() {
            *w = true;
        }
        if let Some(ref tid) = default_trigger_id
            && !tid.is_empty()
        {
            if let Some(ref h) = handle
                && h.active_trigger_id().is_none()
                && !h.opened_without_trigger()
            {
                h.activate_trigger(tid, false);
            }
            root.activate_inline_trigger(tid);
        }
    }

    if let Some(ref h) = handle {
        if h.take_pending_trigger_open() {
            root.mark_trigger_open();
        }
        h.sync_open_state_for_root(&root_id, is_open);
        h.set_root_popup_id(&root_id, Some(root.root_surface.current_content_id()));
        if let Some(active_tid) = h.active_trigger_id() {
            let mut tid_sig = root.trigger_id;
            sync_signal(&mut tid_sig, active_tid.clone());
            let mut aid_sig = root.root_surface.anchor_id;
            sync_signal(&mut aid_sig, active_tid.clone());
            root.notify_trigger_switch(&active_tid);
        }
    } else {
        let active_tid = root.resolved_anchor_id();
        if !active_tid.is_empty() {
            let mut aid_sig = root.root_surface.anchor_id;
            sync_signal(&mut aid_sig, active_tid.clone());
            root.notify_trigger_switch(&active_tid);
        }
    }

    if !is_open && (root.is_opened_via_hover() || root.hover_grace.is_active()) {
        root.record_close_ownership();
    }

    use_drop(move || {
        if let Some((prev_h, prev_id)) = attached.try_write().ok().and_then(|mut g| g.take()) {
            unregister_detached_menu_runtime(&prev_h, &prev_id);
            prev_h.set_root_popup_id(&prev_id, None);
            prev_h.detach_root(&prev_id);
        }
    });
}

/// Root provider managing controlled/uncontrolled open state, modal policy, direction, and lifecycle for [`Menu`](crate::menu::MenuRoot).
#[component]
pub fn MenuRoot(props: MenuRootProps) -> Element {
    let menubar_ctx = try_use_context::<MenubarRuntimeContext>();
    let parent_surface_ctx = try_use_context::<MenuSurfaceContext>();
    let is_menubar_bridged =
        use_hook(|| menubar_ctx.is_some() && parent_surface_ctx.is_none());

    let effective_dir = use_direction_context(props.dir);
    let token = use_stable_id(None);
    let menu_value = use_hook(|| token.to_string());
    let relationships = use_hook(|| {
        if is_menubar_bridged
            && let Some(ref mb) = menubar_ctx
        {
            mb.relationships
                .menu_relationships(mb.relationships.scope().child(menu_value.clone()))
        } else {
            MenuRelationships::new(ScopeHandle::root("menu").child(token))
        }
    });
    let root_id = relationships.root_id().to_owned();
    let _handle_version = use_overlay_handle_version(props.handle.as_any());

    let mut on_open_change_slot: CopyValue<Option<EventHandler<bool>>> =
        use_hook(|| CopyValue::new(None));
    on_open_change_slot.set(props.on_open_change);

    let mut prev_controlled_bridged: CopyValue<Option<bool>> = use_hook(|| {
        if is_menubar_bridged
            && let Some(ref mb) = menubar_ctx
            && (props.open == Some(true) || (props.open.is_none() && props.default_open))
        {
            let _ = mb.open_menu_with_context(
                &menu_value,
                MenuOpenFocusTarget::ContentContainer,
                ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic),
            );
        }
        CopyValue::new(props.open)
    });
    if is_menubar_bridged
        && let Some(ref mb) = menubar_ctx
        && let Some(ctrl_open) = props.open
        && *prev_controlled_bridged.read() != Some(ctrl_open)
    {
        prev_controlled_bridged.set(Some(ctrl_open));
        if ctrl_open {
            let _ = mb.open_menu_with_context(
                &menu_value,
                MenuOpenFocusTarget::ContentContainer,
                ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic),
            );
        } else {
            mb.close_menu(&menu_value);
        }
    }

    let initial_open = if is_menubar_bridged
        && let Some(ref mb) = menubar_ctx
    {
        mb.is_menu_open(&menu_value)
    } else {
        props.open.unwrap_or(props.default_open)
    };
    let mut prev_bridged_open: CopyValue<bool> = use_hook(|| CopyValue::new(initial_open));

    let bridged_mb = menubar_ctx.clone();
    let bridged_val = menu_value.clone();
    let bridged_on_open_change = use_callback(move |next: bool| {
        if let Some(ref mb) = bridged_mb {
            if next {
                let _ = mb.open_menu_with_context(
                    &bridged_val,
                    MenuOpenFocusTarget::ContentContainer,
                    ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic),
                );
            } else {
                mb.close_menu(&bridged_val);
            }
            let now_open = mb.is_menu_open(&bridged_val);
            if now_open != *prev_bridged_open.read() {
                prev_bridged_open.set(now_open);
                if let Some(cb) = *on_open_change_slot.read() {
                    cb.call(now_open);
                }
            }
        }
    });

    if is_menubar_bridged
        && let Some(ref mb) = menubar_ctx
    {
        let now_open = mb.is_menu_open(&menu_value);
        if now_open != *prev_bridged_open.read() {
            prev_bridged_open.set(now_open);
            if let Some(cb) = *on_open_change_slot.read() {
                cb.call(now_open);
            }
        }
    }

    let (controlled_open, default_open_val, explicit_default, open_cb) = if is_menubar_bridged
        && let Some(ref mb) = menubar_ctx
    {
        (
            Some(mb.is_menu_open(&menu_value)),
            false,
            false,
            Some(bridged_on_open_change),
        )
    } else {
        (
            props.open,
            props.default_open,
            props.default_open,
            props.on_open_change,
        )
    };

    let open_state = use_controllable_signal_config(
        ControllableConfig::new(controlled_open, default_open_val)
            .with_explicit_default(explicit_default)
            .with_on_change(open_cb)
            .with_on_change_details(props.on_open_change_details)
            .with_component("MenuRoot")
            .with_prop("open"),
    );

    let bridge = use_hook(|| {
        if is_menubar_bridged
            && let Some(ref mb) = menubar_ctx
        {
            let mb_triggers = mb.clone();
            let mb_arrow = mb.clone();
            let mb_close = mb.clone();
            let val_arrow = menu_value.clone();
            Some(MenubarMenuBridge {
                menubar_root_id: mb.current_root_id(),
                menu_value: menu_value.clone(),
                all_trigger_ids: Rc::new(move || mb_triggers.all_trigger_ids()),
                on_cross_menu_arrow: Rc::new(move |key, on_sub_trigger, in_submenu| {
                    mb_arrow.handle_cross_menu_arrow(&val_arrow, key, on_sub_trigger, in_submenu)
                }),
                close_menubar: Rc::new(move || mb_close.close_all()),
            })
        } else {
            None
        }
    });

    let (
        effective_variant,
        effective_modal,
        resolved_dir,
        effective_loop_focus,
        effective_dismiss_on_window_blur,
        effective_submenu_delay,
        menubar_disabled,
    ) = if is_menubar_bridged
        && let Some(ref mb) = menubar_ctx
    {
        let st = mb.state.read();
        (
            MenuVariant::Menubar,
            st.is_modal(),
            st.direction(),
            st.loop_focus(),
            *mb.dismiss_on_window_blur.read(),
            *mb.submenu_open_delay_ms.read(),
            st.is_disabled(),
        )
    } else {
        (
            MenuVariant::Menu,
            props.modal,
            effective_dir,
            props.loop_focus,
            props.dismiss_on_window_blur,
            props.submenu_open_delay_ms,
            false,
        )
    };

    let trigger_disabled_sig = use_signal(|| false);
    let effective_disabled = props.disabled || *trigger_disabled_sig.read() || menubar_disabled;

    let root = MenuRootContext::new(
        effective_variant,
        relationships,
        open_state,
        props.on_open_change_complete,
        effective_modal,
        resolved_dir,
        effective_loop_focus,
        effective_submenu_delay,
        bridge,
    );

    {
        let mut m = root.modal;
        sync_signal(&mut m, effective_modal);
        let mut dwb = root.dismiss_on_window_blur;
        sync_signal(&mut dwb, effective_dismiss_on_window_blur);
        let mut d = root.dir;
        sync_signal(&mut d, resolved_dir);
        let mut lf = root.loop_focus;
        sync_signal(&mut lf, effective_loop_focus);
        let mut dis = root.disabled;
        sync_signal(&mut dis, effective_disabled);
        let mut orient = root.orientation;
        sync_signal(&mut orient, props.orientation.unwrap_or(Orientation::Vertical));
        let mut hioh = root.highlight_item_on_hover;
        sync_signal(&mut hioh, props.highlight_item_on_hover);
        let mut cpe = root.close_parent_on_esc;
        sync_signal(&mut cpe, props.close_parent_on_esc);
        let mut h_sig = root.handle;
        sync_signal(&mut h_sig, props.handle.as_any().cloned());
        let mut oih_root = root.on_item_highlighted;
        oih_root.set(props.on_item_highlighted);
        let mut oih_surf = root.root_surface.on_item_highlighted;
        oih_surf.set(props.on_item_highlighted);
        let mut surf_dis = root.root_surface.disabled;
        sync_signal(&mut surf_dis, effective_disabled);
        let mut surf_hioh = root.root_surface.highlight_item_on_hover;
        sync_signal(&mut surf_hioh, Some(props.highlight_item_on_hover));
        let mut surf_orient = root.root_surface.orientation;
        sync_signal(&mut surf_orient, props.orientation);
    }

    if is_menubar_bridged
        && let Some(ref mb) = menubar_ctx
    {
        let tid_str = root.trigger_id.read().clone();
        let cid_str = root.root_surface.current_content_id();
        let dom_order = mb
            .state
            .try_peek()
            .ok()
            .and_then(|s| {
                s.menus()
                    .iter()
                    .find(|m| m.value == menu_value)
                    .map(|m| m.dom_order)
            })
            .unwrap_or(usize::MAX);

        let needs_register = mb.state.try_peek().is_ok_and(|s| {
            !s.menus().iter().any(|m| {
                m.value == menu_value
                    && m.trigger_id == tid_str
                    && m.content_id == cid_str
                    && m.disabled == effective_disabled
            })
        });
        if needs_register {
            mb.register_menu(
                MenubarMenuEntry::new(
                    menu_value.clone(),
                    tid_str,
                    cid_str,
                    effective_disabled,
                    dom_order,
                ),
                MenubarMenuHandles {
                    value: menu_value.clone(),
                    skip_exit_animation: root.skip_exit_animation,
                    ignore_close_auto_focus: root.ignore_close_auto_focus,
                    open_focus_target: root.root_surface.open_focus_target,
                    instant_reason: root.instant_reason,
                    surface: root.root_surface.clone(),
                },
            );
        }
    }

    let drop_menubar = if is_menubar_bridged {
        menubar_ctx
    } else {
        None
    };
    let drop_val = menu_value.clone();
    use_drop(move || {
        if let Some(mb) = drop_menubar {
            mb.unregister_menu(&drop_val);
        }
    });

    let is_open = root.is_open();
    use_menu_handle_attachment(
        props.handle.as_any().cloned(),
        root_id,
        is_open,
        props.trigger_id,
        props.default_trigger_id,
        open_state,
        &root,
    );

    use_menu_surface_lifecycle(root.root_surface.clone(), root.clone());

    let build_snapshot = {
        let open_sig = root.open;
        move || {
            let is_open = open_sig.try_peek().map(|g| *g).unwrap_or(false);
            ComponentSnapshot::new().with_field("open", SnapshotValue::Bool(is_open))
        }
    };
    let agent_root = root.clone();
    let reader_snap = build_snapshot;
    use_agent_surface(
        props.agent.as_ref(),
        SurfaceMetaDefaults::new(),
        move || {
            AgentSurface::new("menu", "Menu")
                .with_snapshot(build_snapshot())
                .with_actions(vec![
                    ActionDescriptor::new("open", "Open menu", false),
                    ActionDescriptor::new("close", "Close menu", false),
                ])
        },
        move || {
            Rc::new(
                move |dispatch: &ActionDispatch| match dispatch.action.as_str() {
                    "open" => {
                        let outcome =
                            agent_root.request_open_change_with_context(true, dispatch.ctx);
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            DispatchExecResult::ok()
                        }
                    }
                    "close" => {
                        let event = ChangeEvent::new(false, dispatch.ctx);
                        let outcome = agent_root.close_menu_tree_with_event(true, &event);
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            DispatchExecResult::ok()
                        }
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unsupported menu action: {other}")),
                },
            )
        },
        move || Rc::new(reader_snap),
    );

    if is_menubar_bridged {
        use_context_provider(|| MenubarSingleMenuContext {
            value: menu_value,
            trigger_id: root.trigger_id,
            content_id: root.root_surface.content_id,
            disabled: trigger_disabled_sig,
        });
    }
    use_context_provider(|| MenuActivePortalSurface(root.root_surface.clone()));
    use_context_provider(|| root);

    rsx! { {props.children} }
}

pub use MenuRoot as Menu;
