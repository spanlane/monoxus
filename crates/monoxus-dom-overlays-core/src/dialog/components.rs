use std::{borrow::Cow, rc::Rc};

use dioxus::{core::AttributeValue, prelude::*};
use ui_sdk::{
    agent::{ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, SnapshotValue},
    kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource},
};

use monoxus_dom_foundation::{
    agent::{
        ActionDispatcher, DispatchExecResult, SnapshotReader, SurfaceMetaDefaults,
        current_change_context, use_agent_surface,
    },
    foundation::{
        browser::click_element_by_id,
        compose::{
            collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr, push_event_handler,
        },
        config::use_portal_host_context,
        keyboard::{is_activation_key, is_ime_composing_key},
        overlay::{
            AnyDialogHandle, DialogHandleProp, DismissBehavior, DismissEvent, OverlayPayload,
            OverlayPortalSpec, PortalHost, render_overlay_portal, use_overlay_handle_version,
        },
        shared::{ScopeHandle, use_stable_id},
        state::{
            ControllableConfig, ControllableSignal, DataState, sync_signal,
            use_controllable_signal_config,
        },
    },
};

use super::{
    runtime::{DialogRuntime, use_dialog_runtime},
    state::Dialog,
    types::{
        CloseAutoFocusEvent, DialogCloseFocusPolicy, DialogMode, DialogNestedState,
        DialogOpenFocusPolicy, DialogOutsideInteractionPolicy, DialogScrollLockPolicy,
        EscapeKeyDownEvent, InteractOutsideEvent, OpenAutoFocusEvent, PointerDownOutsideEvent,
    },
};

pub use monoxus_core::dialog::DialogNestingContext;
pub(crate) use monoxus_core::dialog::{use_dialog_handle_attachment, use_dialog_nesting};

pub(crate) fn use_dialog_agent_surface(
    kind: &'static str,
    default_label: String,
    agent: Option<&AgentHints>,
    open_signal: Signal<bool>,
    open_ctl: ControllableSignal<bool>,
) {
    let is_open = open_signal.try_peek().map(|v| *v).unwrap_or(false);
    use_agent_surface(
        agent,
        SurfaceMetaDefaults::default(),
        || {
            AgentSurface::new(kind, default_label)
                .with_snapshot(
                    ComponentSnapshot::new().with_field("open", SnapshotValue::Bool(is_open)),
                )
                .with_action(ActionDescriptor::new("open", "Open dialog", false))
                .with_action(ActionDescriptor::new("close", "Close dialog", false))
        },
        || {
            let dispatcher: ActionDispatcher =
                Rc::new(move |dispatch| match dispatch.action.as_str() {
                    "open" => {
                        let ctx = current_change_context()
                            .unwrap_or_else(|| ChangeContext::agent(ChangeReason::Open));
                        let outcome = open_ctl.set_with_context(true, ctx);
                        DispatchExecResult::ok()
                            .with_canceled(outcome.is_canceled())
                            .with_expected("open", SnapshotValue::Bool(true))
                    }
                    "close" => {
                        let ctx = current_change_context()
                            .unwrap_or_else(|| ChangeContext::agent(ChangeReason::Close));
                        let outcome = open_ctl.set_with_context(false, ctx);
                        DispatchExecResult::ok()
                            .with_canceled(outcome.is_canceled())
                            .with_expected("open", SnapshotValue::Bool(false))
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unsupported action `{other}`")),
                });
            dispatcher
        },
        || {
            let reader: SnapshotReader = Rc::new(move || {
                let open_now = open_signal.try_peek().map(|v| *v).unwrap_or(false);
                ComponentSnapshot::new().with_field("open", SnapshotValue::Bool(open_now))
            });
            reader
        },
    );
}

fn extract_aria_label(attrs: &[Attribute]) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if attr.name == "aria-label" {
            match &attr.value {
                AttributeValue::Text(s) if !s.trim().is_empty() => Some(s.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

#[derive(Clone, Copy)]
pub struct DialogContext {
    pub runtime: Signal<DialogRuntime>,
    pub open: Signal<bool>,
    pub open_ctl: ControllableSignal<bool>,
    pub trigger_id: Signal<Option<String>>,
    pub title_id: Signal<Option<String>>,
    pub description_id: Signal<Option<String>>,
    pub on_open_change: Option<EventHandler<bool>>,
    pub is_alert_dialog: bool,
    pub handle: Signal<Option<AnyDialogHandle>>,
}

#[derive(Clone, Copy)]
pub struct DialogPortalContext {
    pub keep_mounted: Signal<bool>,
}

pub fn try_use_dialog_portal_context() -> Option<DialogPortalContext> {
    try_consume_context::<DialogPortalContext>()
}

/// Reads the typed payload from the enclosing [`DialogRoot`] or [`crate::alert_dialog::AlertDialogRoot`]'s
/// attached handle, subscribing reactively to payload and handle updates.
pub fn use_dialog_payload<P: Clone + 'static>() -> Option<P> {
    let ctx = try_consume_context::<DialogContext>()?;
    let handle = ctx.handle.read().clone()?;
    let _version = use_overlay_handle_version(Some(&handle));
    handle
        .raw_payload()
        .and_then(|payload| payload.downcast_cloned::<P>())
}

fn has_pointer_events_override(style: Option<&str>, class: Option<&str>) -> bool {
    style.is_some_and(|s| s.contains("pointer-events:"))
        || class.is_some_and(|c| {
            c.split_whitespace()
                .any(|tok| matches!(tok, "pointer-events-none" | "pointer-events-auto"))
        })
}

#[derive(Clone, PartialEq, Props)]
pub struct DialogRootProps {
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
    /// Base UI modality prop (`Modal | NonModal | TrapFocus`); takes precedence over compat `mode`.
    #[props(default)]
    pub modal: Option<DialogMode>,
    /// Compat modality prop; bridged to `modal`.
    #[props(default)]
    pub mode: Option<DialogMode>,
    /// Disables dismissing the dialog via outside pointer interactions.
    #[props(default = false)]
    pub disable_pointer_dismissal: bool,
    /// Controlled active trigger ID for detached multi-trigger handles.
    #[props(default, into)]
    pub trigger_id: Option<String>,
    /// Initial active trigger ID for detached multi-trigger handles.
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default, into)]
    pub handle: DialogHandleProp,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[component]
pub fn DialogRoot(props: DialogRootProps) -> Element {
    let DialogRootProps {
        id,
        open,
        default_open,
        on_open_change,
        on_open_change_details,
        on_open_change_complete,
        modal,
        mode,
        disable_pointer_dismissal,
        trigger_id: controlled_trigger_id,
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
            .with_component("Dialog")
            .with_prop("open"),
    );
    let open_signal = open_ctl.signal();
    let is_open = open_signal();
    let (is_nested, nested_open_count) = use_dialog_nesting(is_open);

    let scope_id = use_stable_id(id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("dialog").child(scope_id);

    let mut dialog = Dialog::new(scope, is_open);
    if let Some(m) = modal.or(mode) {
        dialog.lifecycle_mut().set_mode(m);
    }
    if disable_pointer_dismissal {
        dialog.lifecycle_mut().set_disable_pointer_dismissal(true);
    }
    let mut nested_state = DialogNestedState::new(is_nested);
    nested_state.nested_open_dialog_count = nested_open_count;
    dialog.set_nested_state(nested_state);

    let any_handle = handle.as_any().cloned();
    if let Some(ref h) = any_handle {
        for tid in h.registered_trigger_ids() {
            dialog
                .lifecycle_mut()
                .dismiss_layer_mut()
                .register_branch(tid);
        }
    }

    let root_id = dialog.relationships().root_id().to_owned();
    let runtime = use_dialog_runtime(dialog);
    runtime.set_on_open_change(on_open_change);
    runtime.set_on_open_change_complete(on_open_change_complete);
    let mut runtime_sig = use_signal(|| runtime.clone());
    if runtime_sig.peek().dialog() != runtime.dialog() {
        runtime_sig.set(runtime.clone());
    }

    use_dialog_handle_attachment(
        any_handle.clone(),
        root_id,
        is_open,
        controlled_trigger_id,
        default_trigger_id,
        open_signal,
        open_ctl,
        &runtime,
    );

    use_dialog_agent_surface(
        "dialog",
        id.unwrap_or_else(|| String::from("dialog")),
        agent.as_ref(),
        open_signal,
        open_ctl,
    );

    let trigger_id = use_signal(|| None);
    let title_id = use_signal(|| None);
    let description_id = use_signal(|| None);
    let mut handle_sig = use_signal(|| any_handle.clone());
    sync_signal(&mut handle_sig, any_handle);

    use_context_provider(|| DialogContext {
        runtime: runtime_sig,
        open: open_signal,
        open_ctl,
        trigger_id,
        title_id,
        description_id,
        on_open_change,
        is_alert_dialog: false,
        handle: handle_sig,
    });

    rsx! {
        {children}
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DialogTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub handle: DialogHandleProp,
    #[props(default)]
    pub payload: Option<OverlayPayload>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn DialogTrigger(props: DialogTriggerProps) -> Element {
    let DialogTriggerProps {
        id,
        class,
        style,
        disabled,
        handle,
        payload,
        on_click,
        on_key_down,
        on_mounted,
        child,
        attributes,
        children,
    } = props;
    let ctx = try_consume_context::<DialogContext>();
    let stable_fallback = use_stable_id(id.clone().map(Cow::Owned));

    let effective_handle = handle
        .as_any()
        .cloned()
        .or_else(|| ctx.and_then(|c| c.handle.read().clone()));
    let _handle_version = use_overlay_handle_version(effective_handle.as_ref());

    if ctx.is_none() && effective_handle.is_none() {
        panic!(
            "DialogTrigger must be rendered inside a DialogRoot/AlertDialogRoot or provided a `handle`"
        );
    }

    let runtime = ctx.map(|c| c.runtime.read().clone());
    let trigger_attrs = runtime.as_ref().map(|rt| rt.trigger());
    let trig_id = id.unwrap_or_else(|| {
        trigger_attrs
            .as_ref()
            .map(|t| t.id().to_string())
            .unwrap_or_else(|| format!("{stable_fallback}-trigger"))
    });

    if let Some(ref rt) = runtime
        && effective_handle.is_none()
    {
        rt.register_trigger_id(&trig_id);
    }
    if let Some(mut c) = ctx
        && effective_handle.is_none()
        && c.trigger_id.peek().as_deref() != Some(trig_id.as_str())
    {
        c.trigger_id.set(Some(trig_id.clone()));
    }

    let mounted_slot: CopyValue<Option<Rc<MountedData>>> = use_hook(|| CopyValue::new(None));
    let mut registered_handle: CopyValue<Option<(AnyDialogHandle, String)>> =
        use_hook(|| CopyValue::new(None));

    {
        let needs_rebind = {
            let current = registered_handle.try_read().ok().and_then(|g| g.clone());
            match (&current, &effective_handle) {
                (Some((prev_h, prev_id)), Some(next_h)) => prev_h != next_h || prev_id != &trig_id,
                (Some(_), None) | (None, Some(_)) => true,
                (None, None) => false,
            }
        };
        if needs_rebind {
            if let Some((prev_h, prev_id)) = registered_handle
                .try_write()
                .ok()
                .and_then(|mut g| g.take())
            {
                prev_h.unregister_trigger(&prev_id);
            }
            if let Some(ref next_h) = effective_handle {
                let mounted = mounted_slot.try_read().ok().and_then(|g| g.clone());
                next_h.register_trigger(&trig_id, mounted, payload.clone());
                registered_handle.set(Some((next_h.clone(), trig_id.clone())));
            }
        } else if let Some(ref next_h) = effective_handle {
            next_h.update_trigger_payload(&trig_id, payload.clone());
        }
    }

    use_drop(move || {
        if let Some((prev_h, prev_id)) = registered_handle
            .try_write()
            .ok()
            .and_then(|mut g| g.take())
        {
            prev_h.unregister_trigger(&prev_id);
        }
    });

    let (is_active, aria_expanded, data_state, controls) = if let Some(ref h) = effective_handle {
        let expanded = h.is_opened_by_trigger(&trig_id);
        let controls = if expanded {
            h.attached_popup_id()
                .or_else(|| runtime.as_ref().map(|rt| rt.content_element_id()))
        } else {
            None
        };
        (
            expanded,
            if expanded { "true" } else { "false" },
            if expanded { "open" } else { "closed" },
            controls,
        )
    } else if let Some(ref trigger) = trigger_attrs {
        let expanded = trigger.aria_expanded();
        (
            expanded,
            if expanded { "true" } else { "false" },
            trigger.data_state().as_str(),
            trigger.aria_controls().map(str::to_owned),
        )
    } else {
        (false, "false", "closed", None)
    };

    let runtime_for_mount = runtime.clone();
    let handle_for_mount = effective_handle.clone();
    let trig_id_for_mount = trig_id.clone();
    let mut mounted_slot_for_mount = mounted_slot;

    let runtime_for_click = runtime;
    let handle_for_click = effective_handle;
    let trig_id_for_click = trig_id.clone();
    let open_ctl_opt = ctx.map(|c| c.open_ctl);

    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new("id", trig_id, None, false));
    base.push(Attribute::new("type", "button", None, false));
    if disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_bool_data_attr(&mut base, "data-disabled", disabled);
    base.push(Attribute::new("aria-haspopup", "dialog", None, false));
    base.push(Attribute::new("aria-expanded", aria_expanded, None, false));
    push_attr_opt(&mut base, "aria-controls", controls);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", is_active);
    push_bool_data_attr(&mut base, "data-closed", !is_active);
    push_bool_data_attr(&mut base, "data-popup-open", is_active);
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            let data = evt.data();
            if let Ok(mut slot) = mounted_slot_for_mount.try_write() {
                *slot = Some(data.clone());
            }
            if let Some(ref h) = handle_for_mount {
                h.update_trigger_mounted(&trig_id_for_mount, Some(data.clone()));
            }
            if let Some(ref rt) = runtime_for_mount {
                rt.capture_trigger(data);
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if disabled {
                evt.prevent_default();
                return;
            }
            if evt.default_action_enabled() {
                if let Some(ref rt) = runtime_for_click {
                    rt.clear_pointer_dismiss();
                    if !rt.is_open() {
                        rt.mark_trigger_open();
                    }
                }
                if let Some(ref h) = handle_for_click {
                    h.activate_trigger(&trig_id_for_click, true);
                } else if let Some(open_ctl) = open_ctl_opt {
                    open_ctl.set_with_context(
                        true,
                        ChangeContext::new(ChangeReason::Open, ChangeSource::Mouse),
                    );
                }
            }
        })),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler(&mut user, "onmounted", on_mounted);
    if !disabled {
        push_event_handler(&mut user, "onclick", on_click);
    }
    push_event_handler(&mut user, "onkeydown", on_key_down);

    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DialogPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    /// Base UI container alias bridged to [`PortalHost`].
    #[props(default)]
    pub container: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub force_mount: bool,
    pub children: Element,
}

#[component]
pub fn DialogPortal(props: DialogPortalProps) -> Element {
    let DialogPortalProps {
        host,
        container,
        disabled,
        keep_mounted,
        force_mount,
        children,
    } = props;
    let ctx = use_context::<DialogContext>();
    let runtime = ctx.runtime.read().clone();
    runtime.set_portal_keep_mounted(keep_mounted);

    let mut keep_sig = use_signal(|| keep_mounted);
    sync_signal(&mut keep_sig, keep_mounted);
    use_context_provider(|| DialogPortalContext {
        keep_mounted: keep_sig,
    });

    let should_render = force_mount || keep_mounted || runtime.should_render_portal();
    let resolved_host =
        use_portal_host_context(container.or(host), runtime.portal().host().clone());
    let pid = runtime.relationships().scope().qualify("portal");

    render_overlay_portal(OverlayPortalSpec {
        portal_id: pid,
        host: resolved_host,
        should_render,
        force_mount: force_mount || keep_mounted,
        disabled,
        emit_status_attrs: false,
        children,
    })
}

#[allow(clippy::too_many_arguments)]
fn render_dialog_backdrop_surface(
    id: Option<String>,
    class: Option<String>,
    style: Option<String>,
    force_mount: bool,
    keep_mounted: bool,
    force_render: bool,
    child: Option<Callback<Vec<Attribute>, Element>>,
    attributes: Vec<Attribute>,
    children: Option<Element>,
    is_overlay_compat: bool,
) -> Element {
    let ctx = use_context::<DialogContext>();
    let portal_ctx = try_use_dialog_portal_context();
    let effective_keep = keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());
    let runtime = ctx.runtime.read().clone();
    runtime.set_overlay_keep_mounted(effective_keep);

    let is_modal = runtime.lifecycle().mode().is_modal();
    let is_nested = runtime.is_nested_reactive();
    let modal_gate = if is_overlay_compat { is_modal } else { true };
    let should_render = modal_gate
        && (force_render || !is_nested)
        && (force_mount || effective_keep || runtime.should_render_overlay());
    if !should_render {
        return rsx! {};
    }

    let overlay = runtime.overlay();
    let overlay_id = id.unwrap_or_else(|| overlay.id().to_string());
    runtime.register_overlay_id(&overlay_id);
    let is_open = (ctx.open)();
    let open = ctx.open;
    let open_ctl = ctx.open_ctl;
    let is_alert = ctx.is_alert_dialog;
    let data_state = overlay.data_state().as_str();
    let is_closed_state = *overlay.data_state() == DataState::Closed;

    let runtime_for_ptr = runtime.clone();
    let runtime_for_click = runtime.clone();
    let mut mount_cb = runtime.mount_overlay();

    let has_pointer_events = has_pointer_events_override(style.as_deref(), class.as_deref());
    let has_user_select = style.as_deref().is_some_and(|s| s.contains("user-select:"));
    let mut style_parts = Vec::with_capacity(2);
    if !is_open || is_closed_state {
        style_parts.push("pointer-events: none;");
    } else if !has_pointer_events {
        style_parts.push("pointer-events: auto;");
    }
    if !is_overlay_compat && !has_user_select {
        style_parts.push("user-select: none; -webkit-user-select: none;");
    }
    let base_style = (!style_parts.is_empty()).then(|| style_parts.join(" "));

    let mut base = Vec::with_capacity(16);
    base.push(Attribute::new("id", overlay_id, None, false));
    push_attr_opt(&mut base, "style", base_style);
    if !is_overlay_compat {
        base.push(Attribute::new("role", "presentation", None, false));
    }
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", !is_closed_state);
    push_bool_data_attr(&mut base, "data-closed", is_closed_state);
    if is_overlay_compat {
        base.push(Attribute::new("data-overlay", "true", None, false));
    }
    base.push(Attribute::new("aria-hidden", "true", None, false));
    push_attr_opt(
        &mut base,
        "data-starting-style",
        runtime.overlay_data_starting_style(),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        runtime.overlay_data_ending_style(),
    );
    if !force_mount && runtime.is_overlay_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| mount_cb(evt))),
    );
    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |_evt: PointerEvent| {
            if runtime_for_ptr.is_topmost_dialog()
                && runtime_for_ptr.should_dismiss_on_outside_pointer(is_alert)
            {
                runtime_for_ptr.mark_pointer_dismiss();
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if !evt.default_action_enabled() || !*open.peek() {
                return;
            }
            if runtime_for_click.is_topmost_dialog()
                && runtime_for_click.should_dismiss_on_outside_pointer(is_alert)
            {
                runtime_for_click.mark_pointer_dismiss();
                let outcome = open_ctl.set_with_context(
                    false,
                    ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse),
                );
                if outcome.is_canceled() {
                    runtime_for_click.clear_pointer_dismiss();
                }
            }
        })),
    );

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DialogBackdropProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub force_render: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn DialogBackdrop(props: DialogBackdropProps) -> Element {
    let DialogBackdropProps {
        id,
        class,
        style,
        force_mount,
        keep_mounted,
        force_render,
        child,
        attributes,
        children,
    } = props;
    render_dialog_backdrop_surface(
        id,
        class,
        style,
        force_mount,
        keep_mounted,
        force_render,
        child,
        attributes,
        children,
        false,
    )
}

#[derive(Clone, PartialEq, Props)]
pub struct DialogViewportProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn DialogViewport(props: DialogViewportProps) -> Element {
    let DialogViewportProps {
        id,
        class,
        style,
        force_mount,
        keep_mounted,
        child,
        attributes,
        children,
    } = props;
    let ctx = use_context::<DialogContext>();
    let portal_ctx = try_use_dialog_portal_context();
    let effective_keep = keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());
    let runtime = ctx.runtime.read().clone();

    let viewport = runtime.viewport();
    let viewport_id = id.unwrap_or_else(|| viewport.id().to_string());
    runtime.register_viewport_id(&viewport_id);

    let should_render = force_mount || effective_keep || runtime.should_render_content();
    if !should_render {
        return rsx! {};
    }

    let is_open = (ctx.open)();
    let open = ctx.open;
    let open_ctl = ctx.open_ctl;
    let is_alert = ctx.is_alert_dialog;
    let data_state = viewport.data_state().as_str();
    let is_closed_state = *viewport.data_state() == DataState::Closed;
    let is_nested = runtime.is_nested_reactive();
    let nested_open_count = runtime.nested_open_count_reactive();

    let has_pointer_events = has_pointer_events_override(style.as_deref(), class.as_deref());
    let base_pointer_style: Option<&'static str> = if !is_open || is_closed_state {
        Some("pointer-events: none;")
    } else if !has_pointer_events {
        Some("pointer-events: auto;")
    } else {
        None
    };

    let runtime_for_click = runtime.clone();

    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new("id", viewport_id, None, false));
    base.push(Attribute::new("role", viewport.role(), None, false));
    push_attr_opt(&mut base, "style", base_pointer_style);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", !is_closed_state);
    push_bool_data_attr(&mut base, "data-closed", is_closed_state);
    push_bool_data_attr(&mut base, "data-nested", is_nested);
    push_bool_data_attr(&mut base, "data-nested-dialog-open", nested_open_count > 0);
    push_attr_opt(
        &mut base,
        "data-starting-style",
        runtime.content_data_starting_style(),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        runtime.content_data_ending_style(),
    );
    if !force_mount && runtime.is_content_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if !evt.default_action_enabled() || !*open.peek() {
                return;
            }
            if runtime_for_click.is_topmost_dialog()
                && runtime_for_click.should_dismiss_on_outside_pointer(is_alert)
            {
                runtime_for_click.mark_pointer_dismiss();
                let outcome = open_ctl.set_with_context(
                    false,
                    ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse),
                );
                if outcome.is_canceled() {
                    runtime_for_click.clear_pointer_dismiss();
                }
            }
        })),
    );

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DialogPopupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    /// Base UI initial focus policy; takes precedence over compat `open_focus`.
    #[props(default)]
    pub initial_focus: Option<DialogOpenFocusPolicy>,
    /// Base UI final focus policy; takes precedence over compat `close_focus`.
    #[props(default)]
    pub final_focus: Option<DialogCloseFocusPolicy>,
    #[props(default)]
    pub open_focus: Option<DialogOpenFocusPolicy>,
    #[props(default)]
    pub close_focus: Option<DialogCloseFocusPolicy>,
    #[props(default)]
    pub scroll_lock: Option<DialogScrollLockPolicy>,
    #[props(default)]
    pub outside_interaction: Option<DialogOutsideInteractionPolicy>,
    #[props(default)]
    pub prevent_body_pointer_events: Option<bool>,
    #[props(default)]
    pub escape_key_down_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub interact_outside_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn DialogPopup(props: DialogPopupProps) -> Element {
    let DialogPopupProps {
        id,
        class,
        style,
        aria_labelledby,
        aria_describedby,
        force_mount,
        keep_mounted,
        initial_focus,
        final_focus,
        open_focus,
        close_focus,
        scroll_lock,
        outside_interaction,
        prevent_body_pointer_events,
        escape_key_down_behavior,
        interact_outside_behavior,
        on_open_auto_focus,
        on_close_auto_focus,
        on_escape_key_down,
        on_pointer_down_outside,
        on_interact_outside,
        child,
        attributes,
        children,
    } = props;
    render_dialog_popup_surface(
        id,
        class,
        style,
        aria_labelledby,
        aria_describedby,
        force_mount,
        keep_mounted,
        initial_focus.or(open_focus),
        final_focus.or(close_focus),
        scroll_lock,
        outside_interaction,
        prevent_body_pointer_events,
        escape_key_down_behavior,
        interact_outside_behavior,
        on_open_auto_focus,
        on_close_auto_focus,
        on_escape_key_down,
        on_pointer_down_outside,
        on_interact_outside,
        child,
        attributes,
        children,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_dialog_popup_surface(
    id: Option<String>,
    class: Option<String>,
    style: Option<String>,
    aria_labelledby: Option<String>,
    aria_describedby: Option<String>,
    force_mount: bool,
    keep_mounted: bool,
    open_focus: Option<DialogOpenFocusPolicy>,
    close_focus: Option<DialogCloseFocusPolicy>,
    scroll_lock: Option<DialogScrollLockPolicy>,
    outside_interaction: Option<DialogOutsideInteractionPolicy>,
    prevent_body_pointer_events: Option<bool>,
    escape_key_down_behavior: Option<DismissBehavior>,
    interact_outside_behavior: Option<DismissBehavior>,
    on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
    on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    child: Option<Callback<Vec<Attribute>, Element>>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<DialogContext>();
    let portal_ctx = try_use_dialog_portal_context();
    let effective_keep = keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());
    let runtime = ctx.runtime.read().clone();

    runtime.set_content_keep_mounted(effective_keep);
    runtime.set_content_policy_overrides(
        open_focus,
        close_focus,
        scroll_lock,
        outside_interaction,
        prevent_body_pointer_events,
        escape_key_down_behavior,
        interact_outside_behavior,
    );
    runtime.set_content_event_handlers(
        on_open_auto_focus,
        on_close_auto_focus,
        on_escape_key_down,
        on_pointer_down_outside,
        on_interact_outside,
    );

    let should_render = force_mount || effective_keep || runtime.should_render_content();

    let content = if ctx.is_alert_dialog {
        runtime.dialog().content_with_role("alertdialog")
    } else {
        runtime.content()
    };
    let content_id = id.unwrap_or_else(|| content.id().to_string());
    let overlay_id = runtime.overlay_element_id_reactive();
    let viewport_id = runtime.viewport_element_id_reactive();
    let portal_id = runtime.relationships().scope().qualify("portal");

    let latest_cid = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(content_id.clone())));
    {
        let mut prev = latest_cid.borrow_mut();
        if *prev != content_id {
            runtime.unregister_content_id(&prev);
            *prev = content_id.clone();
        }
    }

    if should_render {
        runtime.register_content_id(&content_id);
    } else {
        runtime.unregister_content_id(&content_id);
    }

    let is_open = (ctx.open)();
    let parent_branch = try_consume_context::<monoxus_dom_foundation::foundation::overlay::OverlayBranchContext>();
    monoxus_dom_foundation::foundation::overlay::use_register_parent_overlay_branches(
        parent_branch.clone(),
        is_open,
        vec![content_id.clone(), overlay_id, viewport_id, portal_id],
    );

    let dismiss_details_handler = use_hook(move || {
        let open_for_dismiss = ctx.open;
        let open_ctl_for_dismiss = ctx.open_ctl;
        let runtime_sig = ctx.runtime;
        EventHandler::new(
            move |(evt, change_evt): (DismissEvent, ChangeEvent<bool>)| {
                let is_currently_open = open_for_dismiss.try_peek().map(|o| *o).unwrap_or(false);
                if !is_currently_open {
                    return;
                }
                let was_pointer = matches!(evt, DismissEvent::PointerDownOutside);
                let rt_close = runtime_sig.peek().clone();
                if was_pointer {
                    rt_close.mark_pointer_dismiss();
                } else {
                    rt_close.clear_pointer_dismiss();
                }
                let outcome = open_ctl_for_dismiss.set_with_event(false, &change_evt);
                if outcome.is_canceled() {
                    rt_close.clear_pointer_dismiss();
                }
            },
        )
    });
    runtime.set_dismiss_details_callback(ctx.is_alert_dialog, Some(dismiss_details_handler));

    let cid_for_drop = latest_cid.clone();
    let runtime_for_drop = runtime.clone();
    use_drop(move || {
        let current_cid = cid_for_drop.borrow().clone();
        runtime_for_drop.set_dismiss_callback(false, None);
        runtime_for_drop.set_dismiss_details_callback(false, None);
        runtime_for_drop.unregister_content_id(&current_cid);
        runtime_for_drop.set_content_keep_mounted(false);
        runtime_for_drop.set_content_policy_overrides(None, None, None, None, None, None, None);
        runtime_for_drop.set_content_event_handlers(None, None, None, None, None);
    });

    let rt_reg_branch = runtime.clone();
    let rt_unreg_branch = runtime.clone();
    let branch_ctx = monoxus_dom_foundation::foundation::overlay::use_overlay_branch_provider();
    monoxus_dom_foundation::foundation::overlay::bind_overlay_branch_callbacks(
        &branch_ctx,
        move |branch: String| rt_reg_branch.register_branch(branch),
        move |branch: &str| rt_unreg_branch.unregister_branch(branch),
    );

    let has_explicit_labelledby = aria_labelledby.is_some()
        || attributes.iter().any(|attr| attr.name == "aria-labelledby");
    let has_explicit_describedby = aria_describedby.is_some()
        || attributes.iter().any(|attr| attr.name == "aria-describedby");
    let mut applied_labelledby: CopyValue<Option<String>> = use_hook(|| CopyValue::new(None));
    let mut applied_describedby: CopyValue<Option<String>> = use_hook(|| CopyValue::new(None));

    // Sync `aria-labelledby` / `aria-describedby` from child `DialogTitle` / `DialogDescription`
    // in a dedicated effect scope so mounting/unmounting title or description never dirties
    // `DialogContent` or re-renders `{children}` (e.g. `CommandDialog` subtrees).
    use_effect(use_reactive(
        (
            &should_render,
            &content_id,
            &has_explicit_labelledby,
            &has_explicit_describedby,
        ),
        move |(rendered, cid, explicit_label, explicit_desc)| {
            let title_val = ctx.title_id.read().clone();
            let desc_val = ctx.description_id.read().clone();
            if !rendered || cid.is_empty() {
                if applied_labelledby.try_read().is_ok_and(|v| v.is_some()) {
                    applied_labelledby.set(None);
                }
                if applied_describedby.try_read().is_ok_and(|v| v.is_some()) {
                    applied_describedby.set(None);
                }
                return;
            }
            let Some(doc) = oxidase::dom::Document::current() else {
                return;
            };
            let Some(el) = doc.element_by_id(&cid) else {
                return;
            };
            if explicit_label {
                if applied_labelledby.try_read().is_ok_and(|v| v.is_some()) {
                    applied_labelledby.set(None);
                }
            } else {
                match title_val {
                    Some(val) if !val.is_empty() => {
                        if el.get_attribute("aria-labelledby").as_deref() != Some(val.as_str()) {
                            el.set_attribute("aria-labelledby", &val);
                        }
                        if applied_labelledby
                            .try_read()
                            .is_ok_and(|cur| cur.as_deref() != Some(val.as_str()))
                        {
                            applied_labelledby.set(Some(val));
                        }
                    }
                    _ => {
                        let had_applied = applied_labelledby
                            .try_write()
                            .ok()
                            .and_then(|mut w| w.take())
                            .is_some();
                        if had_applied && el.get_attribute("aria-labelledby").is_some() {
                            el.remove_attribute("aria-labelledby");
                        }
                    }
                }
            }
            if explicit_desc {
                if applied_describedby.try_read().is_ok_and(|v| v.is_some()) {
                    applied_describedby.set(None);
                }
            } else {
                match desc_val {
                    Some(val) if !val.is_empty() => {
                        if el.get_attribute("aria-describedby").as_deref() != Some(val.as_str()) {
                            el.set_attribute("aria-describedby", &val);
                        }
                        if applied_describedby
                            .try_read()
                            .is_ok_and(|cur| cur.as_deref() != Some(val.as_str()))
                        {
                            applied_describedby.set(Some(val));
                        }
                    }
                    _ => {
                        let had_applied = applied_describedby
                            .try_write()
                            .ok()
                            .and_then(|mut w| w.take())
                            .is_some();
                        if had_applied && el.get_attribute("aria-describedby").is_some() {
                            el.remove_attribute("aria-describedby");
                        }
                    }
                }
            }
        },
    ));

    if !should_render {
        return rsx! {};
    }

    let labelledby = aria_labelledby.or_else(|| ctx.title_id.peek().clone());
    let describedby = aria_describedby.or_else(|| ctx.description_id.peek().clone());
    let role = content.role();
    let aria_modal = if content.aria_modal() {
        "true"
    } else {
        "false"
    };
    let data_state = content.data_state().as_str();
    let is_closed_state = *content.data_state() == DataState::Closed;

    let has_pointer_events = has_pointer_events_override(style.as_deref(), class.as_deref());
    let is_nested = runtime.is_nested_reactive();
    let nested_open_count = runtime.nested_open_count_reactive();
    let base_style = if !is_open || is_closed_state {
        format!("pointer-events: none; --nested-dialogs: {nested_open_count};")
    } else if !has_pointer_events {
        format!("pointer-events: auto; --nested-dialogs: {nested_open_count};")
    } else {
        format!("--nested-dialogs: {nested_open_count};")
    };
    let active_dir = monoxus_dom_foundation::foundation::shared::use_active_direction_context().map(|d| d.as_str());

    let runtime_for_key = runtime.clone();
    let mut mount_cb = runtime.mount_content();

    let mut base = Vec::with_capacity(21);
    base.push(Attribute::new("id", content_id, None, false));
    push_attr_opt(&mut base, "dir", active_dir);
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new("role", role, None, false));
    base.push(Attribute::new("aria-modal", aria_modal, None, false));
    push_attr_opt(&mut base, "aria-labelledby", labelledby);
    push_attr_opt(&mut base, "aria-describedby", describedby);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", !is_closed_state);
    push_bool_data_attr(&mut base, "data-closed", is_closed_state);
    push_bool_data_attr(&mut base, "data-nested", is_nested);
    push_bool_data_attr(&mut base, "data-nested-dialog-open", nested_open_count > 0);
    push_attr_opt(
        &mut base,
        "data-starting-style",
        runtime.content_data_starting_style(),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        runtime.content_data_ending_style(),
    );
    if !force_mount && runtime.is_content_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("tabindex", "-1", None, false));
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| mount_cb(evt))),
    );
    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            if is_ime_composing_key(&evt) {
                return;
            }
            if runtime_for_key.handle_tab_keydown(&evt) {
                return;
            }
            if runtime_for_key.handle_escape_keydown(&evt) {
                return;
            }
            let key = evt.key();
            if matches!(
                key,
                Key::Named(
                    dioxus::html::input_data::keyboard_types::NamedKey::ArrowUp
                        | dioxus::html::input_data::keyboard_types::NamedKey::ArrowDown
                        | dioxus::html::input_data::keyboard_types::NamedKey::ArrowLeft
                        | dioxus::html::input_data::keyboard_types::NamedKey::ArrowRight
                        | dioxus::html::input_data::keyboard_types::NamedKey::Home
                        | dioxus::html::input_data::keyboard_types::NamedKey::End
                        | dioxus::html::input_data::keyboard_types::NamedKey::Enter
                )
            ) || matches!(&key, Key::Character(ch) if ch == " ")
            {
                evt.stop_propagation();
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            evt.stop_propagation();
        })),
    );

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DialogTitleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn DialogTitle(props: DialogTitleProps) -> Element {
    let DialogTitleProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let mut ctx = use_context::<DialogContext>();
    let title_id = id.unwrap_or_else(|| ctx.runtime.peek().title().id().to_string());
    if ctx.title_id.peek().as_deref() != Some(title_id.as_str()) {
        ctx.title_id.set(Some(title_id.clone()));
    }
    let mut tid_drop = use_hook(|| CopyValue::new(title_id.clone()));
    if tid_drop
        .try_read()
        .is_ok_and(|cur| cur.as_str() != title_id.as_str())
    {
        tid_drop.set(title_id.clone());
    }
    let mut title_sig = ctx.title_id;
    use_drop(move || {
        let drop_id = tid_drop.try_read().map(|g| g.clone()).unwrap_or_default();
        if title_sig
            .try_peek()
            .is_ok_and(|sig| sig.as_deref() == Some(drop_id.as_str()))
            && let Ok(mut sig) = title_sig.try_write()
            && sig.as_deref() == Some(drop_id.as_str())
        {
            *sig = None;
        }
    });

    let base = vec![Attribute::new("id", title_id, None, false)];
    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        h2 {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DialogDescriptionProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn DialogDescription(props: DialogDescriptionProps) -> Element {
    let DialogDescriptionProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let mut ctx = use_context::<DialogContext>();
    let desc_id = id.unwrap_or_else(|| ctx.runtime.peek().description().id().to_string());
    if ctx.description_id.peek().as_deref() != Some(desc_id.as_str()) {
        ctx.description_id.set(Some(desc_id.clone()));
    }
    let mut did_drop = use_hook(|| CopyValue::new(desc_id.clone()));
    if did_drop
        .try_read()
        .is_ok_and(|cur| cur.as_str() != desc_id.as_str())
    {
        did_drop.set(desc_id.clone());
    }
    let mut desc_sig = ctx.description_id;
    use_drop(move || {
        let drop_id = did_drop.try_read().map(|g| g.clone()).unwrap_or_default();
        if desc_sig
            .try_peek()
            .is_ok_and(|sig| sig.as_deref() == Some(drop_id.as_str()))
            && let Ok(mut sig) = desc_sig.try_write()
            && sig.as_deref() == Some(drop_id.as_str())
        {
            *sig = None;
        }
    });

    let base = vec![Attribute::new("id", desc_id, None, false)];
    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        p {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DialogCloseProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn DialogClose(props: DialogCloseProps) -> Element {
    let DialogCloseProps {
        id,
        class,
        style,
        disabled,
        on_click,
        on_key_down,
        on_mounted,
        agent,
        child,
        attributes,
        children,
    } = props;
    let ctx = use_context::<DialogContext>();
    let runtime = ctx.runtime.read().clone();
    let close = runtime.close();
    let stable_fallback = use_stable_id(None);
    let close_id = id.unwrap_or_else(|| format!("{stable_fallback}-close"));
    let open_ctl = ctx.open_ctl;
    let data_state = close.data_state().as_str();

    let mut close_id_slot = use_hook(|| CopyValue::new(close_id.clone()));
    close_id_slot.set(close_id.clone());
    let mut disabled_slot = use_hook(|| CopyValue::new(disabled));
    disabled_slot.set(disabled);
    let aria_label = extract_aria_label(&attributes);
    use_agent_surface(
        agent.as_ref(),
        SurfaceMetaDefaults::default(),
        || {
            let label = aria_label.unwrap_or_else(|| close_id.clone());
            AgentSurface::new("button", label)
                .with_disabled(disabled)
                .with_snapshot(ComponentSnapshot::new())
                .with_action(ActionDescriptor::new("press", "Close dialog", false))
        },
        || {
            let dispatcher: ActionDispatcher = Rc::new(move |dispatch| {
                if dispatch.action != "press" {
                    return DispatchExecResult::ok()
                        .with_host_error(format!("unsupported action `{}`", dispatch.action));
                }
                if disabled_slot.try_read().map(|g| *g).unwrap_or(false) {
                    return DispatchExecResult::ok().with_canceled(true);
                }
                let dom_id = close_id_slot
                    .try_read()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                if !dom_id.is_empty() && click_element_by_id(&dom_id) {
                    return DispatchExecResult::ok();
                }
                let change_ctx = current_change_context()
                    .unwrap_or_else(|| ChangeContext::agent(ChangeReason::Close));
                let outcome = open_ctl.set_with_context(false, change_ctx);
                DispatchExecResult::ok().with_canceled(outcome.is_canceled())
            });
            dispatcher
        },
        || Rc::new(ComponentSnapshot::new) as SnapshotReader,
    );

    let runtime_for_ptr = runtime.clone();
    let runtime_for_key = runtime.clone();
    let mut mount_cb = runtime.mount_close();

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new("id", close_id, None, false));
    base.push(Attribute::new("type", "button", None, false));
    if disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_bool_data_attr(&mut base, "data-disabled", disabled);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| mount_cb(evt))),
    );
    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |_evt: PointerEvent| {
            if !disabled {
                runtime_for_ptr.mark_pointer_dismiss();
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            if !disabled && !is_ime_composing_key(&evt) && is_activation_key(&evt.key()) {
                runtime_for_key.clear_pointer_dismiss();
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if disabled {
                evt.prevent_default();
                return;
            }
            if evt.default_action_enabled() {
                open_ctl.set_with_context(
                    false,
                    ChangeContext::new(ChangeReason::Close, ChangeSource::Mouse),
                );
            }
        })),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler(&mut user, "onmounted", on_mounted);
    if !disabled {
        push_event_handler(&mut user, "onclick", on_click);
    }
    push_event_handler(&mut user, "onkeydown", on_key_down);

    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}
