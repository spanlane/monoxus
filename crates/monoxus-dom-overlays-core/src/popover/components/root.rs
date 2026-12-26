use std::{borrow::Cow, rc::Rc};

use dioxus::prelude::*;
use monoxus_core::popover::use_popover_handle_attachment;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, cancel_current_agent_action, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    overlay::{FloatingLayer, PlacementSide, PopoverHandleProp, use_overlay_handle_version},
    shared::{ScopeHandle, use_stable_id},
    state::{ControllableConfig, sync_signal, use_controllable_signal_config},
};
use crate::popover::{
    components::PopoverContext,
    relationships::PopoverRelationships,
    runtime::use_popover_runtime_with_ctl,
    state::Popover,
    types::{POPOVER_GEOMETRY_NAMESPACE, PopoverModalMode, PopoverModalProp},
};

#[derive(Props, Clone, PartialEq)]
pub struct PopoverRootProps {
    #[props(default, into)]
    pub id: Option<String>,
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
    #[props(default, into)]
    pub modal: PopoverModalProp,
    #[props(default, into)]
    pub trigger_id: Option<String>,
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default, into)]
    pub handle: PopoverHandleProp,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[component]
pub fn PopoverRoot(props: PopoverRootProps) -> Element {
    let PopoverRootProps {
        id,
        open,
        default_open,
        on_open_change,
        on_open_change_details,
        on_open_change_complete,
        modal,
        trigger_id,
        default_trigger_id,
        handle,
        agent,
        children,
    } = props;

    let open_ctl = use_controllable_signal_config(
        ControllableConfig::new(open, default_open)
            .with_explicit_default(default_open)
            .with_on_change(on_open_change)
            .with_on_change_details(on_open_change_details)
            .with_component("PopoverRoot")
            .with_prop("open"),
    );
    let open_signal = open_ctl.signal();

    let scope_id = use_stable_id(id.clone().map(Cow::Owned)).into_owned();
    let scope = ScopeHandle::root("popover").child(scope_id);
    let relationships = PopoverRelationships::new(scope.clone());
    let root_id = relationships.root_id().to_owned();

    let _handle_version = use_overlay_handle_version(handle.as_any());
    let mut handle_sig = use_signal(|| handle.as_any().cloned());
    sync_signal(&mut handle_sig, handle.as_any().cloned());

    let is_open = open_signal();
    let handle_active_trigger_id = trigger_id
        .clone()
        .filter(|tid| !tid.is_empty())
        .or_else(|| handle.as_any().and_then(|h| h.active_trigger_id()));
    let handle_active_trigger_mounted = handle.as_any().and_then(|h| h.active_trigger_mounted());

    let modal_mode = modal.resolve().unwrap_or(PopoverModalMode::False);
    let mut popover = Popover::new(scope, is_open).with_modal_mode(modal_mode);

    let floating = FloatingLayer::new(PlacementSide::Bottom)
        .with_side_offset(4.0)
        .with_avoid_collisions(true)
        .with_collision_padding(8.0)
        .with_namespace(POPOVER_GEOMETRY_NAMESPACE);
    popover = popover.with_floating(floating);
    if let Some(any_handle) = handle.as_any() {
        if modal_mode == PopoverModalMode::True {
            if let Some(ref active_tid) = handle_active_trigger_id
                && !active_tid.is_empty()
            {
                popover
                    .lifecycle_mut()
                    .dismiss_layer_mut()
                    .register_branch(active_tid.clone());
            }
        } else {
            for tid in any_handle.registered_trigger_ids() {
                popover
                    .lifecycle_mut()
                    .dismiss_layer_mut()
                    .register_branch(tid);
            }
        }
    }

    let runtime = use_popover_runtime_with_ctl(
        popover,
        open_ctl,
        handle_active_trigger_id,
        handle_active_trigger_mounted,
    );
    runtime.set_on_open_change_complete(on_open_change_complete);
    let mut runtime_sig = use_signal(|| runtime.clone());
    if runtime_sig.peek().popover() != runtime.popover() {
        runtime_sig.set(runtime.clone());
    }

    use_popover_handle_attachment(
        handle.as_any().cloned(),
        root_id,
        is_open,
        trigger_id,
        default_trigger_id,
        open_ctl,
        &runtime,
    );

    let agent_label = id.unwrap_or_else(|| "Popover".to_owned());
    use_agent_surface(
        agent.as_ref(),
        SurfaceMetaDefaults::default(),
        move || {
            AgentSurface::new("popover", agent_label)
                .with_snapshot(
                    ComponentSnapshot::new().with_field("open", SnapshotValue::Bool(is_open)),
                )
                .with_action(ActionDescriptor::new("open", "Open popover", false))
                .with_action(ActionDescriptor::new("close", "Close popover", false))
                .with_action(ActionDescriptor::new("toggle", "Toggle popover", false))
        },
        move || {
            Rc::new(move |dispatch| {
                let cur = open_ctl.try_peek_cloned().unwrap_or(false);
                let next = match dispatch.action.as_str() {
                    "open" => true,
                    "close" => false,
                    "toggle" => !cur,
                    other => {
                        return DispatchExecResult::ok()
                            .with_host_error(format!("unknown popover action: {other}"));
                    }
                };
                let outcome = open_ctl.set_with_context(next, dispatch.ctx);
                if outcome.is_canceled() {
                    cancel_current_agent_action();
                    return DispatchExecResult::ok().with_canceled(true);
                }
                DispatchExecResult::ok().with_expected("open", SnapshotValue::Bool(next))
            })
        },
        move || {
            Rc::new(move || {
                let open_now = open_ctl.try_peek_cloned().unwrap_or(false);
                ComponentSnapshot::new().with_field("open", SnapshotValue::Bool(open_now))
            })
        },
    );

    let title_id = use_signal(|| None);
    let description_id = use_signal(|| None);
    let content_id = use_signal(|| None);

    use_context_provider(|| PopoverContext {
        runtime: runtime_sig,
        open: open_signal,
        open_ctl,
        on_open_change,
        relationships: relationships.clone(),
        title_id,
        description_id,
        content_id,
        handle: handle_sig,
    });

    rsx! {
        {children}
    }
}
