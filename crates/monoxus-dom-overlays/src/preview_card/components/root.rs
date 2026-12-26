use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_core::preview_card::use_preview_card_handle_attachment;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, cancel_current_agent_action, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    host::dom_host,
    overlay::{PreviewCardHandleProp, use_overlay_handle_version},
    shared::{ScopeHandle, use_stable_id},
    state::{ControllableConfig, sync_signal, use_controllable_signal_config},
};
use crate::preview_card::{
    components::PreviewCardRootContext,
    relationships::PreviewCardRelationships,
    runtime::use_preview_card_runtime_with_ctl,
    state::PreviewCard as PreviewCardState,
    types::{PREVIEW_CARD_DEFAULT_CLOSE_DELAY_MS, PREVIEW_CARD_DEFAULT_OPEN_DELAY_MS},
};

#[derive(Clone, PartialEq, Props)]
pub struct PreviewCardRootProps {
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
    #[props(default = PREVIEW_CARD_DEFAULT_OPEN_DELAY_MS)]
    pub open_delay: u64,
    #[props(default = PREVIEW_CARD_DEFAULT_CLOSE_DELAY_MS)]
    pub close_delay: u64,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = true)]
    pub ignore_non_keyboard_focus: bool,
    #[props(default, into)]
    pub trigger_id: Option<String>,
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default, into)]
    pub handle: PreviewCardHandleProp,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[component]
pub fn PreviewCardRoot(props: PreviewCardRootProps) -> Element {
    let open_ctl = use_controllable_signal_config(
        ControllableConfig::new(props.open, props.default_open)
            .with_explicit_default(props.default_open)
            .with_on_change(props.on_open_change)
            .with_on_change_details(props.on_open_change_details)
            .with_component("PreviewCardRoot")
            .with_prop("open"),
    );
    let open_signal = open_ctl.signal();

    let stable_id = use_stable_id(None);
    let scope_id = props.id.clone().unwrap_or_else(|| stable_id.into_owned());
    let scope = ScopeHandle::root("preview-card").child(scope_id);
    let relationships = PreviewCardRelationships::new(scope.clone());
    let root_id = relationships.root_id().to_owned();

    let _handle_version = use_overlay_handle_version(props.handle.as_any());
    let mut handle_sig = use_signal(|| props.handle.as_any().cloned());
    sync_signal(&mut handle_sig, props.handle.as_any().cloned());

    let is_open = open_signal();
    let handle_attachment = use_preview_card_handle_attachment(
        dom_host().lane_id(),
        props.handle.as_any().cloned(),
        root_id.clone(),
        is_open,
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

    let mut preview_card = PreviewCardState::new(scope, is_open)
        .with_open_delay_ms(props.open_delay)
        .with_close_delay_ms(props.close_delay)
        .with_disabled(props.disabled)
        .with_ignore_non_keyboard_focus(props.ignore_non_keyboard_focus);
    if let Some(any_handle) = props.handle.as_any() {
        for tid in any_handle.registered_trigger_ids() {
            preview_card
                .lifecycle_mut()
                .dismiss_layer_mut()
                .register_branch(tid);
        }
    }

    let on_open_change_complete = props.on_open_change_complete.map(|handler| {
        Rc::new(move |open_val: bool| {
            handler.call(open_val);
        }) as Rc<dyn Fn(bool)>
    });

    let runtime = use_preview_card_runtime_with_ctl(
        preview_card,
        open_ctl,
        on_open_change_complete,
        handle_active_trigger_id,
        handle_active_trigger_mounted,
    );
    let mut runtime_sig = use_signal(|| runtime.clone());
    runtime_sig.set(runtime.clone());

    handle_attachment.sync_runtime(
        &runtime,
        props.trigger_id.as_deref(),
        props.default_trigger_id.as_deref(),
    );

    let agent_label = props.id.clone().unwrap_or_else(|| "PreviewCard".to_owned());
    let disabled = props.disabled;
    use_agent_surface(
        props.agent.as_ref(),
        SurfaceMetaDefaults::default(),
        move || {
            let mut surface = AgentSurface::new("preview-card", agent_label)
                .with_disabled(disabled)
                .with_snapshot(
                    ComponentSnapshot::new().with_field("open", SnapshotValue::Bool(is_open)),
                );
            if !disabled {
                surface = surface
                    .with_action(ActionDescriptor::new("open", "Open preview card", false))
                    .with_action(ActionDescriptor::new("close", "Close preview card", false));
            }
            surface
        },
        move || {
            Rc::new(move |dispatch| {
                if disabled {
                    return DispatchExecResult::ok().with_host_error("preview-card is disabled");
                }
                let next = match dispatch.action.as_str() {
                    "open" => true,
                    "close" => false,
                    other => {
                        return DispatchExecResult::ok()
                            .with_host_error(format!("unknown preview-card action: {other}"));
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

    use_context_provider(|| PreviewCardRootContext {
        runtime: runtime_sig,
        open: open_signal,
        on_open_change: props.on_open_change,
        relationships: relationships.clone(),
        handle: handle_sig,
    });

    rsx! {
        {props.children}
    }
}

pub use PreviewCardRoot as PreviewCard;
