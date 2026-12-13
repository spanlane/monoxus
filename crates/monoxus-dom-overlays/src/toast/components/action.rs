use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{
    collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr, push_event_handler,
};
use crate::toast::attrs::ToastActionAttrs;
use crate::toast::components::{
    element_has_content, provider::use_toast_toaster_id, root::ToastRootContext,
    viewport::ToastViewportContext,
};
use crate::toast::runtime::{default_fallback_viewport_id, toast, try_toast_store_signal};
use crate::toast::types::{ToastActionData, ToastActionEvent, ToastId, ToastType};

#[derive(Props, Clone, PartialEq)]
pub struct ToastActionProps {
    /// Optional accessible label (`aria-label`) describing the action for screen readers.
    #[props(default, into)]
    pub alt_text: Option<String>,
    /// Target toast ID (`None` inherits from enclosing [`ToastRootContext`]).
    #[props(default)]
    pub toast_id: Option<ToastId>,
    /// Optional toaster isolation identifier (`None` inherits from enclosing root/viewport/provider).
    #[props(default, into)]
    pub toaster_id: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default = false)]
    pub cancel: bool,
    /// When `true`, clicking automatically dismisses the toast unless `event.prevent_default()`
    /// is called. Defaults to `false` (Base UI contract; opt-in `SonnerCompat` enables `true`).
    #[props(default = false)]
    pub auto_dismiss: bool,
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

/// Action button inside [`crate::toast::ToastRoot`] inheriting `toast_id` and `toast.action`
/// metadata from [`ToastRootContext`].
///
/// Suppresses DOM rendering when neither explicit `children` nor store action label exists.
#[component]
pub fn ToastAction(props: ToastActionProps) -> Element {
    let sonner_compat = crate::compat::toast::is_sonner_compat_active();
    let root_ctx = try_use_context::<ToastRootContext>();
    let resolved_toaster_id = use_toast_toaster_id(props.toaster_id.as_deref());
    let fallback_vp = try_use_context::<ToastViewportContext>()
        .map(|ctx| ctx.viewport_id.read().clone())
        .unwrap_or_else(|| default_fallback_viewport_id(resolved_toaster_id.as_deref()));

    let toast_id = props
        .toast_id
        .or_else(|| root_ctx.map(|ctx| *ctx.toast_id.read()));
    let toast_type = root_ctx
        .map(|ctx| *ctx.toast_type.read())
        .unwrap_or(ToastType::Default);

    let store_action: Option<ToastActionData> = toast_id.and_then(|id| {
        try_toast_store_signal(resolved_toaster_id.as_deref()).and_then(|sig| {
            sig.read()
                .toasts
                .iter()
                .find(|t| t.id == id)
                .and_then(|t| {
                    if props.cancel {
                        t.meta.cancel.clone()
                    } else {
                        t.meta.action.clone()
                    }
                })
        })
    });

    let has_explicit_children = element_has_content(&props.children);
    let fallback_label = store_action
        .as_ref()
        .map(|a| a.label.clone())
        .filter(|l| !l.is_empty());

    if !has_explicit_children && fallback_label.is_none() {
        return rsx! {};
    }

    let resolved_alt_text = props
        .alt_text
        .clone()
        .or_else(|| store_action.as_ref().map(|a| a.alt_text.clone()))
        .filter(|s| !s.is_empty());
    let attrs = ToastActionAttrs::with_type(resolved_alt_text, toast_type);
    let should_auto_dismiss = props.auto_dismiss || sonner_compat;
    let store_on_click = if props.on_click.is_none() {
        store_action.and_then(|a| a.on_click)
    } else {
        None
    };

    let mut base = Vec::with_capacity(6);
    base.push(Attribute::new("type", attrs.r#type, None, false));
    push_attr_opt(&mut base, "aria-label", attrs.aria_label);
    base.push(Attribute::new("data-type", attrs.data_type, None, false));
    push_bool_data_attr(&mut base, "data-button", !props.cancel);
    push_bool_data_attr(&mut base, "data-cancel", props.cancel);
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let mut default_prevented = !evt.default_action_enabled();
                if let Some(cb) = store_on_click {
                    let action_evt = ToastActionEvent::new();
                    cb.call(action_evt.clone());
                    if action_evt.is_default_prevented() {
                        default_prevented = true;
                        evt.prevent_default();
                    }
                }
                if should_auto_dismiss
                    && !default_prevented
                    && let Some(id) = toast_id
                {
                    toast::dismiss_for_toaster(resolved_toaster_id.as_deref(), Some(id));
                    crate::toast::hotkey::handle_post_dismiss_focus_for_toaster(
                        resolved_toaster_id.as_deref(),
                        Some(id),
                        &fallback_vp,
                    );
                }
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onclick", props.on_click);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            if has_explicit_children {
                {props.children}
            } else if let Some(ref label) = fallback_label {
                "{label}"
            }
        }
    }
}
