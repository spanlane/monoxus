use std::{borrow::Cow, rc::Rc};

use dioxus::prelude::*;
use ui_sdk::{
    drawer::DrawerOpenChangeReason,
    kernel::{ChangeContext, ChangeReason, ChangeSource},
};

use crate::{
    compat::drawer::{push_drawer_dim_var, push_drawer_progress_var},
    foundation::{
        compose::{
            collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr, push_event_handler,
        },
        config::use_portal_host_context,
        keyboard::{is_activation_key, is_ime_composing_key},
        overlay::{
            AnyDrawerHandle, DrawerHandleProp, OverlayPayload, OverlayPortalSpec, PortalHost,
            render_overlay_portal, use_overlay_handle_version,
        },
        shared::use_stable_id,
        state::{DataState, sync_signal},
    },
};

use super::super::{
    context::{DrawerContext, DrawerPortalContext, try_use_drawer_portal_context},
    runtime::SwipeReleaseGuardState,
};

#[derive(Clone, PartialEq, Props)]
pub struct DrawerTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    /// Optional detached drawer handle binding this trigger outside `DrawerRoot`.
    #[props(default, into)]
    pub handle: DrawerHandleProp,
    /// Optional payload associated with this trigger when activated via a handle.
    #[props(default)]
    pub payload: Option<OverlayPayload>,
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
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn DrawerTrigger(props: DrawerTriggerProps) -> Element {
    let DrawerTriggerProps {
        id,
        handle,
        payload,
        class,
        style,
        disabled,
        on_click,
        on_key_down,
        on_mounted,
        child,
        attributes,
        children,
    } = props;

    let ctx = try_consume_context::<DrawerContext>();
    let stable_fallback = use_stable_id(id.clone().map(Cow::Owned));

    let effective_handle = handle
        .as_any()
        .cloned()
        .or_else(|| ctx.and_then(|c| c.handle.read().clone()));
    let _handle_version = use_overlay_handle_version(effective_handle.as_ref());

    if ctx.is_none() && effective_handle.is_none() {
        panic!(
            "DrawerTrigger must be rendered inside a DrawerRoot/DrawerNestedRoot or provided a `handle`"
        );
    }

    let runtime = ctx.map(|c| c.runtime.read().clone());
    let trigger_attrs = runtime.as_ref().map(|rt| rt.trigger().with_disabled(disabled));
    let trig_id = id.unwrap_or_else(|| {
        if effective_handle.is_some() {
            format!("{stable_fallback}-trigger")
        } else {
            trigger_attrs
                .as_ref()
                .map(|t| t.id().to_string())
                .unwrap_or_else(|| format!("{stable_fallback}-trigger"))
        }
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
    let mut registered_handle: CopyValue<Option<(AnyDrawerHandle, String)>> =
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
                .or_else(|| runtime.as_ref().map(|rt| rt.popup_element_id()))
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
    let direction_str = runtime.as_ref().map(|rt| rt.direction().as_str());

    let runtime_for_mount = runtime.clone();
    let handle_for_mount = effective_handle.clone();
    let trig_id_for_mount = trig_id.clone();
    let mut mounted_slot_for_mount = mounted_slot;

    let runtime_for_click = runtime;
    let handle_for_click = effective_handle;
    let trig_id_for_click = trig_id.clone();
    let open_ctl_opt = ctx.map(|c| c.open_ctl);
    let open_sig_opt = ctx.map(|c| c.open);

    let mut base = Vec::with_capacity(16);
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
    push_attr_opt(&mut base, "data-drawer-direction", direction_str);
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
                }
                if let Some(ref h) = handle_for_click {
                    if h.is_opened_by_trigger(&trig_id_for_click) {
                        h.close();
                    } else {
                        h.activate_trigger(&trig_id_for_click, true);
                    }
                } else if let (Some(open_ctl), Some(open_sig)) = (open_ctl_opt, open_sig_opt) {
                    let currently_open = open_sig.try_peek().map(|v| *v).unwrap_or(false);
                    let next_open = !currently_open;
                    let reason = if next_open {
                        ChangeReason::Open
                    } else {
                        ChangeReason::Close
                    };
                    open_ctl.set_with_context(
                        next_open,
                        ChangeContext::new(reason, ChangeSource::Mouse),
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
pub struct DrawerPortalProps {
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
pub fn DrawerPortal(props: DrawerPortalProps) -> Element {
    let DrawerPortalProps {
        host,
        container,
        disabled,
        keep_mounted,
        force_mount,
        children,
    } = props;
    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read().clone();
    runtime.set_portal_keep_mounted(keep_mounted);

    let mut keep_sig = use_signal(|| keep_mounted);
    sync_signal(&mut keep_sig, keep_mounted);
    use_context_provider(|| DrawerPortalContext {
        keep_mounted: keep_sig,
    });

    let should_render = force_mount || keep_mounted || runtime.should_render_portal();
    let resolved_host =
        use_portal_host_context(host.or(container), runtime.portal().host().clone());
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
fn render_backdrop_surface(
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
    let ctx = use_context::<DrawerContext>();
    let portal_ctx = try_use_drawer_portal_context();
    let effective_keep =
        keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());

    let runtime = ctx.runtime.read().clone();
    runtime.set_backdrop_keep_mounted(effective_keep);

    let is_nested = runtime.is_nested_reactive();
    let should_render = (force_render || !is_nested)
        && (force_mount || effective_keep || runtime.should_render_backdrop());
    if !should_render {
        return rsx! {};
    }

    let frontmost_height = *ctx.frontmost_height.read();
    let metrics = runtime.visual_metrics();
    let is_open = (ctx.open)();
    let is_dragging = runtime.is_dragging_reactive();
    let swipe_open = runtime.swipe_open_frame_reactive();
    let effective_swipe_progress = if let Some(frame) = swipe_open {
        frame.backdrop_progress
    } else if is_open && !is_nested {
        metrics.swipe_progress
    } else {
        0.0
    };
    let show_height = !is_nested
        && frontmost_height > 0.0
        && ((is_open && metrics.swipe_progress > 0.0)
            || swipe_open.is_some_and(|frame| frame.open_progress > 0.0));

    let backdrop = runtime
        .backdrop()
        .with_swiping(is_dragging || swipe_open.is_some())
        .with_swipe_progress(effective_swipe_progress)
        .with_drawer_height(show_height.then_some(frontmost_height))
        .with_pointer_events_none(!is_open || !runtime.is_modal());
    let overlay_compat = runtime.overlay();

    let backdrop_id = id.unwrap_or_else(|| {
        if is_overlay_compat {
            overlay_compat.id().to_string()
        } else {
            backdrop.id().to_string()
        }
    });
    runtime.register_backdrop_id(&backdrop_id);

    let open = ctx.open;
    let open_ctl = ctx.open_ctl;
    let data_state = backdrop.data_state().as_str();
    let is_closed_state = *backdrop.data_state() == DataState::Closed;

    let runtime_for_ptr = runtime.clone();
    let runtime_for_click = runtime.clone();

    let has_pointer_events = style
        .as_deref()
        .is_some_and(|s| s.contains("pointer-events:"));
    let mut style_parts = Vec::with_capacity(8);
    if !is_open || is_closed_state || !runtime.is_modal() || backdrop.pointer_events_none() {
        style_parts.push(String::from("pointer-events: none;"));
    } else if !has_pointer_events {
        style_parts.push(String::from("pointer-events: auto;"));
    }
    style_parts.push(String::from("user-select: none; -webkit-user-select: none;"));
    for (var_name, var_val) in backdrop.inline_style_vars() {
        style_parts.push(format!("{var_name}: {var_val};"));
    }
    // Compat CSS custom properties strictly isolated in `compat::drawer`.
    push_drawer_progress_var(&mut style_parts, metrics.progress);
    push_drawer_dim_var(&mut style_parts, metrics.dim);
    let base_style = style_parts.join(" ");

    let mut base = Vec::with_capacity(22);
    base.push(Attribute::new("id", backdrop_id, None, false));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new("role", backdrop.role(), None, false));
    base.push(Attribute::new("aria-hidden", "true", None, false));
    base.push(Attribute::new("data-state", data_state, None, false));
    push_attr_opt(&mut base, "data-open", backdrop.data_open());
    push_attr_opt(&mut base, "data-closed", backdrop.data_closed());
    push_attr_opt(
        &mut base,
        "data-starting-style",
        backdrop.data_starting_style(),
    );
    push_attr_opt(&mut base, "data-ending-style", backdrop.data_ending_style());
    push_attr_opt(&mut base, "data-swiping", backdrop.data_swiping());
    push_attr_opt(
        &mut base,
        "data-swipe-dismiss",
        backdrop.data_swipe_dismiss(),
    );
    push_attr_opt(&mut base, "data-snap-points", backdrop.data_snap_points());
    base.push(Attribute::new(
        "data-drawer-direction",
        overlay_compat.data_drawer_direction(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-side",
        overlay_compat.data_side(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-dragging", is_dragging.then_some(""));
    push_attr_opt(&mut base, "data-nested", overlay_compat.data_nested());
    push_attr_opt(
        &mut base,
        "data-nested-open",
        overlay_compat.data_nested_open(),
    );
    push_attr_opt(
        &mut base,
        "data-interactive",
        overlay_compat.data_interactive(),
    );
    if is_overlay_compat {
        base.push(Attribute::new("data-overlay", "true", None, false));
    }
    if !force_mount && runtime.is_backdrop_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }
    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |_evt: PointerEvent| {
            if runtime_for_ptr.swipe_release_guard_state()
                == SwipeReleaseGuardState::AwaitingFreshPress
            {
                runtime_for_ptr.disarm_swipe_release_guard();
            }
            if runtime_for_ptr.is_topmost_drawer()
                && runtime_for_ptr.can_dismiss_with(DrawerOpenChangeReason::OutsidePress)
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
            if runtime_for_click.is_topmost_drawer()
                && runtime_for_click.can_dismiss_with(DrawerOpenChangeReason::OutsidePress)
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
pub struct DrawerBackdropProps {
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

/// Backdrop layer displayed beneath [`crate::drawer::DrawerViewport`] / [`crate::drawer::DrawerPopup`].
///
/// Automatically suppressed for nested drawers unless `force_render: true`, and for
/// `NonModal` / `TrapFocus` drawers unless `force_mount: true`.
#[component]
pub fn DrawerBackdrop(props: DrawerBackdropProps) -> Element {
    render_backdrop_surface(
        props.id,
        props.class,
        props.style,
        props.force_mount,
        props.keep_mounted,
        props.force_render,
        props.child,
        props.attributes,
        props.children,
        false,
    )
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerOverlayProps {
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

/// Compat alias wrapping [`DrawerBackdrop`] while preserving `data-overlay="true"`.
#[component]
pub fn DrawerOverlay(props: DrawerOverlayProps) -> Element {
    render_backdrop_surface(
        props.id,
        props.class,
        props.style,
        props.force_mount,
        props.keep_mounted,
        props.force_render,
        props.child,
        props.attributes,
        props.children,
        true,
    )
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerTitleProps {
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
pub fn DrawerTitle(props: DrawerTitleProps) -> Element {
    let DrawerTitleProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let mut ctx = use_context::<DrawerContext>();
    let title_id = id.unwrap_or_else(|| ctx.runtime.read().title().id().to_string());
    if ctx.title_id.peek().as_deref() != Some(title_id.as_str()) {
        ctx.title_id.set(Some(title_id.clone()));
    }
    let tid_drop = title_id.clone();
    let mut title_sig = ctx.title_id;
    use_drop(move || {
        if let Ok(mut sig) = title_sig.try_write()
            && sig.as_deref() == Some(tid_drop.as_str())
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
pub struct DrawerDescriptionProps {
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
pub fn DrawerDescription(props: DrawerDescriptionProps) -> Element {
    let DrawerDescriptionProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let mut ctx = use_context::<DrawerContext>();
    let desc_id = id.unwrap_or_else(|| ctx.runtime.read().description().id().to_string());
    if ctx.description_id.peek().as_deref() != Some(desc_id.as_str()) {
        ctx.description_id.set(Some(desc_id.clone()));
    }
    let did_drop = desc_id.clone();
    let mut desc_sig = ctx.description_id;
    use_drop(move || {
        if let Ok(mut sig) = desc_sig.try_write()
            && sig.as_deref() == Some(did_drop.as_str())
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
pub struct DrawerCloseProps {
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
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn DrawerClose(props: DrawerCloseProps) -> Element {
    let DrawerCloseProps {
        id,
        class,
        style,
        disabled,
        on_click,
        on_key_down,
        on_mounted,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read().clone();
    let close = runtime.close().with_disabled(disabled);
    let close_id = id.unwrap_or_else(|| close.id().to_string());
    let open_ctl = ctx.open_ctl;
    let data_state = close.data_state().as_str();
    let is_open = *close.data_state() == DataState::Open;

    let runtime_for_ptr = runtime.clone();
    let runtime_for_key = runtime;

    let mut base = Vec::with_capacity(12);
    base.push(Attribute::new("id", close_id, None, false));
    base.push(Attribute::new("type", "button", None, false));
    if disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_bool_data_attr(&mut base, "data-disabled", disabled);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", is_open);
    push_bool_data_attr(&mut base, "data-closed", !is_open);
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
