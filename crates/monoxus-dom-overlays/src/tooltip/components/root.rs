use std::{borrow::Cow, cell::Cell, rc::Rc};

use dioxus::prelude::*;
use monoxus_core::tooltip::use_tooltip_handle_attachment;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, cancel_current_agent_action, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    host::dom_host,
    overlay::{TooltipHandleProp, use_overlay_handle_version},
    shared::{ScopeHandle, use_stable_id},
    state::{ControllableConfig, sync_signal, use_controllable_signal_config},
};
use crate::tooltip::{
    components::{TooltipProviderContext, TooltipRootContext},
    relationships::TooltipRelationships,
    runtime::{use_tooltip_provider_runtime, use_tooltip_runtime_with_ctl},
    state::{Tooltip, TooltipProvider as TooltipProviderDef},
    types::TooltipTrackCursorAxis,
};

#[derive(Props, Clone, PartialEq)]
pub struct TooltipRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub delay_duration: Option<u64>,
    #[props(default)]
    pub skip_delay_duration: Option<u64>,
    #[props(default)]
    pub disable_hoverable_content: Option<bool>,
    #[props(default)]
    pub disable_hoverable_popup: Option<bool>,
    #[props(default)]
    pub close_on_trigger_click: Option<bool>,
    #[props(default)]
    pub ignore_non_keyboard_focus: Option<bool>,
    #[props(default)]
    pub track_cursor_axis: TooltipTrackCursorAxis,
    #[props(default, into)]
    pub trigger_id: Option<String>,
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default, into)]
    pub handle: TooltipHandleProp,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[component]
pub fn TooltipRoot(props: TooltipRootProps) -> Element {
    let initial_default_open = if props.disabled {
        false
    } else {
        props.default_open
    };
    let open_ctl = use_controllable_signal_config(
        ControllableConfig::new(props.open, initial_default_open)
            .with_explicit_default(props.default_open)
            .with_on_change(props.on_open_change)
            .with_on_change_details(props.on_open_change_details)
            .with_component("TooltipRoot")
            .with_prop("open"),
    );
    let open_signal = open_ctl.signal();
    let mut disabled_slot = use_hook(|| CopyValue::new(props.disabled));
    disabled_slot.set(props.disabled);

    let scope_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("tooltip").child(scope_id);
    let relationships = TooltipRelationships::new(scope.clone());
    let root_id = relationships.root_id().to_owned();

    let _handle_version = use_overlay_handle_version(props.handle.as_any());
    let mut handle_sig = use_signal(|| props.handle.as_any().cloned());
    sync_signal(&mut handle_sig, props.handle.as_any().cloned());

    let parent_provider_ctx = try_consume_context::<TooltipProviderContext>();
    let effective_disable_hoverable = props
        .disable_hoverable_popup
        .or(props.disable_hoverable_content);

    let fallback_scope = ScopeHandle::root("tooltip")
        .child(format!("{}-fallback-provider", relationships.root_id()));
    let mut fallback_provider_def = TooltipProviderDef::new(fallback_scope);
    if let Some(delay) = props.delay_duration {
        fallback_provider_def = fallback_provider_def.with_delay_duration_ms(delay);
    }
    if let Some(skip) = props.skip_delay_duration {
        fallback_provider_def = fallback_provider_def.with_skip_delay_duration_ms(skip);
    }
    if let Some(dhc) = effective_disable_hoverable {
        fallback_provider_def = fallback_provider_def.with_disable_hoverable_content(dhc);
    }
    if let Some(cotc) = props.close_on_trigger_click {
        fallback_provider_def = fallback_provider_def.with_close_on_trigger_click(cotc);
    }
    if let Some(inkf) = props.ignore_non_keyboard_focus {
        fallback_provider_def = fallback_provider_def.with_ignore_non_keyboard_focus(inkf);
    }
    let fallback_provider_runtime = use_tooltip_provider_runtime(fallback_provider_def);

    // Preserve parent TooltipProvider shared skip-delay & active-tooltip state even when
    // per-root override props are supplied (`LD-09`).
    let effective_provider_runtime = match parent_provider_ctx {
        Some(ctx) => ctx.runtime.read().with_overrides(
            props.delay_duration,
            props.skip_delay_duration,
            effective_disable_hoverable,
            props.close_on_trigger_click,
            props.ignore_non_keyboard_focus,
        ),
        None => fallback_provider_runtime,
    };

    let is_open = if props.disabled {
        false
    } else {
        open_signal()
    };
    let handle_attachment = use_tooltip_handle_attachment(
        dom_host().lane_id(),
        props.handle.as_any().cloned(),
        root_id.clone(),
        is_open,
        props.disabled,
        open_ctl,
    );

    let handle_active_trigger_id = props
        .trigger_id
        .clone()
        .filter(|tid| !tid.is_empty())
        .or_else(|| props.handle.as_any().and_then(|h| h.active_trigger_id()));
    let handle_active_trigger_mounted = props
        .handle
        .as_any()
        .and_then(|h| h.active_trigger_mounted());

    let prev_open = use_hook(|| Rc::new(Cell::new(false)));
    let was_open = prev_open.get();
    if is_open && !was_open {
        if effective_provider_runtime.active_tooltip_id().as_deref()
            != Some(relationships.root_id())
        {
            effective_provider_runtime.request_open(relationships.root_id(), true);
        }
    } else if !is_open
        && was_open
        && effective_provider_runtime.active_tooltip_id().as_deref()
            == Some(relationships.root_id())
    {
        effective_provider_runtime.request_close(relationships.root_id());
    }
    prev_open.set(is_open);

    let mut tooltip =
        Tooltip::new(scope, is_open).with_provider(effective_provider_runtime.provider().clone());
    let handle_trigger_ids = props
        .handle
        .as_any()
        .map(|h| h.registered_trigger_ids())
        .unwrap_or_default();
    for tid in &handle_trigger_ids {
        tooltip
            .lifecycle_mut()
            .dismiss_layer_mut()
            .register_branch(tid.clone());
    }

    let prov_for_agent = effective_provider_runtime.clone();
    let runtime = use_tooltip_runtime_with_ctl(
        tooltip,
        Some(effective_provider_runtime),
        open_ctl,
        props.on_open_change_complete,
        props.disabled,
        handle_active_trigger_id,
        handle_active_trigger_mounted,
        handle_trigger_ids,
        props.track_cursor_axis,
    );
    let mut runtime_sig = use_signal(|| runtime.clone());
    runtime_sig.set(runtime.clone());

    handle_attachment.sync_runtime(
        &runtime,
        props.trigger_id.as_deref(),
        props.default_trigger_id.as_deref(),
    );

    {
        let rt_for_disabled = runtime.clone();
        use_effect(use_reactive((&props.disabled,), move |(is_disabled,)| {
            if is_disabled {
                rt_for_disabled.suppress_for_disabled();
                if open_ctl.try_peek_cloned().unwrap_or(false) {
                    open_ctl.set_with_context(
                        false,
                        ChangeContext::new(
                            ChangeReason::Programmatic,
                            ChangeSource::Programmatic,
                        ),
                    );
                }
            }
        }));
    }

    let agent_label = props.id.clone().unwrap_or_else(|| "Tooltip".to_owned());
    let rid_for_agent = root_id;
    use_agent_surface(
        props.agent.as_ref(),
        SurfaceMetaDefaults::default(),
        move || {
            AgentSurface::new("tooltip", agent_label)
                .with_snapshot(
                    ComponentSnapshot::new().with_field("open", SnapshotValue::Bool(is_open)),
                )
                .with_action(ActionDescriptor::new("open", "Open tooltip", false))
                .with_action(ActionDescriptor::new("close", "Close tooltip", false))
        },
        move || {
            Rc::new(move |dispatch| {
                let next = match dispatch.action.as_str() {
                    "open" => true,
                    "close" => false,
                    other => {
                        return DispatchExecResult::ok()
                            .with_host_error(format!("unknown tooltip action: {other}"));
                    }
                };
                if next && disabled_slot.try_read().is_ok_and(|d| *d) {
                    cancel_current_agent_action();
                    return DispatchExecResult::ok().with_canceled(true);
                }
                let outcome = open_ctl.set_with_context(next, dispatch.ctx);
                if outcome.is_canceled() {
                    cancel_current_agent_action();
                    return DispatchExecResult::ok().with_canceled(true);
                }
                if outcome.is_accepted() {
                    if next {
                        prov_for_agent.request_open(rid_for_agent.clone(), true);
                    } else {
                        prov_for_agent.request_close(&rid_for_agent);
                    }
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

    use_context_provider(|| TooltipRootContext {
        runtime: runtime_sig,
        open: open_signal,
        on_open_change: props.on_open_change,
        relationships: relationships.clone(),
        handle: handle_sig,
    });
    use_context_provider(|| runtime.floating_tooltip_context());

    rsx! {
        {props.children}
    }
}
