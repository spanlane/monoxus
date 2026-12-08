use crate::agent::{DispatchExecResult, SurfaceMetaDefaults, use_agent_surface};
use crate::toast::runtime::{toast, toast_store_signal};
use crate::toast::types::{ToastConfig, normalize_toaster_id};
use dioxus::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use ui_sdk::agent::{
    ActionDescriptor, ActionDispatch, AgentHints, AgentSurface, ComponentSnapshot, SnapshotValue,
};

#[derive(Clone, Copy)]
pub(crate) struct ToastProviderContext {
    pub toaster_id: Signal<Option<String>>,
}

/// Resolves the effective `toaster_id` from an explicit prop override, enclosing
/// `ToastViewport` context, or enclosing `ToastProvider` context.
pub(crate) fn use_toast_toaster_id(explicit: Option<&str>) -> Option<String> {
    if let Some(tid) = normalize_toaster_id(explicit) {
        return Some(tid);
    }
    if let Some(vp_ctx) = try_use_context::<crate::toast::components::viewport::ToastViewportContext>()
    {
        if let Some(tid) = vp_ctx.toaster_id.read().clone() {
            return Some(tid);
        }
    }
    if let Some(provider_ctx) = try_use_context::<ToastProviderContext>() {
        return provider_ctx.toaster_id.read().clone();
    }
    None
}

#[derive(Props, Clone, PartialEq)]
pub struct ToastProviderProps {
    /// Optional isolation identifier routing this provider and its descendant viewports
    /// to a dedicated `ToastStore` (`None` uses the default global `TOAST_STORE`).
    #[props(default, into)]
    pub toaster_id: Option<String>,
    #[props(default)]
    pub config: Option<ToastConfig>,
    #[props(default)]
    pub close_button: Option<bool>,
    #[props(default)]
    pub expand: Option<bool>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

fn sync_provider_config(
    toaster_id: Option<&str>,
    config: Option<ToastConfig>,
    close_button: Option<bool>,
    expand: Option<bool>,
) {
    if config.is_none() && close_button.is_none() && expand.is_none() {
        return;
    }
    let mut store_sig = toast_store_signal(toaster_id);
    let mut next = config.unwrap_or_else(|| store_sig.peek().config.clone());
    if let Some(cb) = close_button {
        next.close_button = cb;
    }
    if let Some(exp) = expand {
        next.expand = exp;
    }
    if store_sig.peek().config != next {
        let mut store = store_sig.write();
        store.config = next;
        store.sync_interaction_state();
    }
}

/// Optional configuration context provider establishing defaults (and optional `toaster_id`
/// store isolation) for descendant toast viewports.
#[component]
pub fn ToastProvider(props: ToastProviderProps) -> Element {
    let normalized_toaster_id = normalize_toaster_id(props.toaster_id.as_deref());
    let mut toaster_id_sig = use_signal(|| normalized_toaster_id.clone());
    if *toaster_id_sig.peek() != normalized_toaster_id {
        toaster_id_sig.set(normalized_toaster_id.clone());
    }
    use_context_provider(|| ToastProviderContext {
        toaster_id: toaster_id_sig,
    });

    let last_seen = use_hook(|| {
        sync_provider_config(
            normalized_toaster_id.as_deref(),
            props.config.clone(),
            props.close_button,
            props.expand,
        );
        Rc::new(RefCell::new((
            normalized_toaster_id.clone(),
            props.config.clone(),
            props.close_button,
            props.expand,
        )))
    });

    let mut tracked_props = use_signal(|| {
        (
            normalized_toaster_id.clone(),
            props.config.clone(),
            props.close_button,
            props.expand,
        )
    });

    {
        let current = (
            normalized_toaster_id.clone(),
            props.config.clone(),
            props.close_button,
            props.expand,
        );
        let mut prev = last_seen.borrow_mut();
        if *prev != current {
            *prev = current.clone();
            tracked_props.set(current);
        }
    }

    use_effect(move || {
        let (tid, cfg, cb, exp) = tracked_props.read().clone();
        sync_provider_config(tid.as_deref(), cfg, cb, exp);
    });

    let store_sig = toast_store_signal(normalized_toaster_id.as_deref());
    let has_active_toasts = store_sig.read().has_active_toasts();
    let mut effective_hints = props.agent.clone().unwrap_or_default();
    if !has_active_toasts {
        effective_hints.hidden = true;
    }
    let build_provider_snapshot = move || {
        let tid = toaster_id_sig.peek().clone();
        let sig = toast_store_signal(tid.as_deref());
        let store = sig.peek();
        let active_count = store.toasts.len() as i64;
        let items: Vec<String> = store.toasts.iter().map(|t| t.title.clone()).collect();
        ComponentSnapshot::new()
            .with_field("count", SnapshotValue::Int(active_count))
            .with_field("paused", SnapshotValue::Bool(store.paused))
            .with_field("expanded", SnapshotValue::Bool(store.expanded))
            .with_items(items)
    };
    let reader_snap = build_provider_snapshot;
    use_agent_surface(
        Some(&effective_hints),
        SurfaceMetaDefaults::new(),
        move || {
            AgentSurface::new("toast", "Notifications")
                .with_snapshot(build_provider_snapshot())
                .with_actions(vec![
                    ActionDescriptor::new("dismiss", "Dismiss all active toasts", false),
                    ActionDescriptor::new("pause", "Pause active toast timers", false),
                ])
        },
        move || {
            Rc::new(
                move |dispatch: &ActionDispatch| match dispatch.action.as_str() {
                    "dismiss" => {
                        let tid = toaster_id_sig.peek().clone();
                        toast::dismiss_for_toaster(tid.as_deref(), None);
                        DispatchExecResult::ok()
                    }
                    "pause" => {
                        let tid = toaster_id_sig.peek().clone();
                        toast_store_signal(tid.as_deref()).write().pause_all();
                        DispatchExecResult::ok()
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unsupported toast action: {other}")),
                },
            )
        },
        move || Rc::new(reader_snap),
    );

    rsx! {
        {props.children}
    }
}
