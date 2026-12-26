use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use ui_sdk::agent::{
    ActionDescriptor, ActionDispatch, AgentHints, AgentSurface, ComponentSnapshot, SnapshotValue,
};

use monoxus_dom_foundation::agent::{DispatchExecResult, SurfaceMetaDefaults, use_agent_surface};
use crate::toast::runtime::{
    ToastManager, allocate_local_provider_store, register_toast_provider_mount, toast,
    toast_store_signal, unregister_local_provider_store, unregister_toast_provider_mount,
};
use crate::toast::types::{ToastConfig, normalize_toaster_id};

#[derive(Clone, Copy)]
pub(crate) struct ToastProviderContext {
    pub toaster_id: Signal<Option<String>>,
}

/// Resolves the effective `toaster_id` from an explicit prop override, enclosing
/// `ToastRoot` context, enclosing `ToastViewport` context, or enclosing `ToastProvider` context.
pub(crate) fn use_toast_toaster_id(explicit: Option<&str>) -> Option<String> {
    if let Some(tid) = normalize_toaster_id(explicit) {
        return Some(tid);
    }
    if let Some(root_ctx) = try_use_context::<crate::toast::components::root::ToastRootContext>()
        && let Some(tid) = root_ctx.toaster_id.read().clone()
    {
        return Some(tid);
    }
    if let Some(vp_ctx) =
        try_use_context::<crate::toast::components::viewport::ToastViewportContext>()
        && let Some(tid) = vp_ctx.toaster_id.read().clone()
    {
        return Some(tid);
    }
    if let Some(provider_ctx) = try_use_context::<ToastProviderContext>() {
        return provider_ctx.toaster_id.read().clone();
    }
    None
}

#[derive(Props, Clone, PartialEq)]
pub struct ToastProviderProps {
    /// Default auto-dismiss timeout (defaults to `5000ms` or `config.duration`; `Duration::ZERO`
    /// disables auto-dismiss completely).
    #[props(default)]
    pub timeout: Option<Duration>,
    /// Maximum number of simultaneously visible non-limited toasts (defaults to `3` or
    /// `config.visible_toasts`).
    #[props(default)]
    pub limit: Option<usize>,
    /// Optional external [`ToastManager`] (e.g. from [`crate::toast::create_toast_manager`] or
    /// [`ToastManager::global`]). Takes priority over `toaster_id` and local store allocation.
    #[props(default)]
    pub toast_manager: Option<ToastManager>,
    /// Optional isolation identifier routing this provider and its descendant viewports
    /// to a dedicated named `ToastStore` when `toast_manager` is not supplied.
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
    timeout: Option<Duration>,
    limit: Option<usize>,
    close_button: Option<bool>,
    expand: Option<bool>,
) {
    let mut store_sig = toast_store_signal(toaster_id);
    let mut next = config.unwrap_or_else(|| store_sig.peek().config.clone());
    if let Some(cb) = close_button {
        next.close_button = cb;
    }
    if let Some(exp) = expand {
        next.expand = exp;
    }
    let effective_timeout = timeout.unwrap_or(next.duration);
    let effective_limit = limit.unwrap_or(next.visible_toasts);

    let config_changed = store_sig.peek().config != next;
    let provider_props_changed = store_sig.peek().config.duration != effective_timeout
        || store_sig.peek().config.visible_toasts != effective_limit;

    if config_changed || provider_props_changed {
        let mut store = store_sig.write();
        if config_changed {
            store.config = next;
            store.sync_interaction_state();
        }
        store.sync_provider_props(effective_timeout, effective_limit);
    }
}

/// Configuration and store isolation provider for descendant toast viewports and
/// [`crate::toast::use_toast_manager`] hooks.
///
/// Store binding priority:
/// 1. `toast_manager` (if supplied)
/// 2. `toaster_id` (if supplied and non-empty)
/// 3. Isolated provider-local store signal (allocated per mounted `ToastProvider` instance)
#[component]
pub fn ToastProvider(props: ToastProviderProps) -> Element {
    let local_store_id = use_hook(|| Rc::new(RefCell::new(None::<String>)));

    let explicit_tid = normalize_toaster_id(props.toaster_id.as_deref());
    let resolved_toaster_id: Option<String> = if let Some(ref mgr) = props.toast_manager {
        mgr.toaster_id().map(str::to_string)
    } else if let Some(tid) = explicit_tid {
        Some(tid)
    } else {
        let mut slot = local_store_id.borrow_mut();
        let id = slot
            .get_or_insert_with(|| {
                let (local_id, _sig) = allocate_local_provider_store();
                local_id
            })
            .clone();
        Some(id)
    };

    let registered_mount_key = use_hook(|| {
        let initial_key = normalize_toaster_id(resolved_toaster_id.as_deref());
        register_toast_provider_mount(initial_key.as_deref());
        Rc::new(RefCell::new(Some(initial_key)))
    });

    {
        let next_key = normalize_toaster_id(resolved_toaster_id.as_deref());
        let prev_key = {
            let mut slot = registered_mount_key.borrow_mut();
            if slot.as_ref() != Some(&next_key) {
                slot.replace(next_key.clone())
            } else {
                None
            }
        };
        if let Some(old_key) = prev_key {
            unregister_toast_provider_mount(old_key.as_deref());
            register_toast_provider_mount(next_key.as_deref());
        }
    }

    use_drop({
        let local_store_id = Rc::clone(&local_store_id);
        let registered_mount_key = Rc::clone(&registered_mount_key);
        move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if let Some(mounted_key) = registered_mount_key.borrow_mut().take() {
                    unregister_toast_provider_mount(mounted_key.as_deref());
                }
                if let Some(local_id) = local_store_id.borrow_mut().take() {
                    unregister_local_provider_store(&local_id);
                }
            }));
        }
    });

    let mut toaster_id_sig = use_signal(|| resolved_toaster_id.clone());
    if *toaster_id_sig.peek() != resolved_toaster_id {
        toaster_id_sig.set(resolved_toaster_id.clone());
    }
    use_context_provider(|| ToastProviderContext {
        toaster_id: toaster_id_sig,
    });

    let last_seen = use_hook(|| {
        sync_provider_config(
            resolved_toaster_id.as_deref(),
            props.config.clone(),
            props.timeout,
            props.limit,
            props.close_button,
            props.expand,
        );
        Rc::new(RefCell::new((
            resolved_toaster_id.clone(),
            props.config.clone(),
            props.timeout,
            props.limit,
            props.close_button,
            props.expand,
        )))
    });

    let mut tracked_props = use_signal(|| {
        (
            resolved_toaster_id.clone(),
            props.config.clone(),
            props.timeout,
            props.limit,
            props.close_button,
            props.expand,
        )
    });

    {
        let current = (
            resolved_toaster_id.clone(),
            props.config.clone(),
            props.timeout,
            props.limit,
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
        let (tid, cfg, timeout, limit, cb, exp) = tracked_props.read().clone();
        sync_provider_config(tid.as_deref(), cfg, timeout, limit, cb, exp);
    });

    let store_sig = toast_store_signal(resolved_toaster_id.as_deref());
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
