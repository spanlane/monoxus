use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{collect_user_attrs, merge_props, push_attr_opt};
use crate::toast::attrs::ToastCloseAttrs;
use crate::toast::components::{
    provider::use_toast_toaster_id, root::ToastRootContext, viewport::ToastViewportContext,
};
use crate::toast::runtime::{default_fallback_viewport_id, toast, toast_store_signal};
use crate::toast::types::{ToastId, ToastType};

#[derive(Props, Clone, PartialEq)]
pub struct ToastCloseProps {
    /// Target toast ID to dismiss (`None` inherits from enclosing [`ToastRootContext`]).
    #[props(default)]
    pub toast_id: Option<ToastId>,
    /// Optional toaster isolation identifier (`None` inherits from enclosing root/viewport/provider).
    #[props(default, into)]
    pub toaster_id: Option<String>,
    #[props(default, into)]
    pub aria_label: Option<String>,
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

/// Accessible dismiss trigger button inheriting `toast_id` from [`ToastRootContext`].
///
/// Sets `aria-hidden="true"` when `!expanded && !has_focus` and publishes `data-type`.
/// Emits `data-radix-toast-announce-exclude="true"` strictly inside opt-in
/// `monoxus::compat::toast::SonnerCompat`.
#[component]
pub fn ToastClose(props: ToastCloseProps) -> Element {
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
    let expanded = root_ctx.map(|ctx| *ctx.expanded.read()).unwrap_or(false);
    let mut has_focus = use_signal(|| false);

    let store_sig = toast_store_signal(resolved_toaster_id.as_deref());
    let store = store_sig.read();
    let attrs = ToastCloseAttrs::with_state(&store.config, toast_type, expanded, *has_focus.read());
    let label = props.aria_label.unwrap_or(attrs.aria_label);

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("type", attrs.r#type, None, false));
    base.push(Attribute::new("aria-label", label, None, false));
    push_attr_opt(&mut base, "aria-hidden", attrs.aria_hidden);
    base.push(Attribute::new("data-type", attrs.data_type, None, false));
    base.push(Attribute::new("data-close-button", "", None, false));
    if sonner_compat {
        let compat_attrs = crate::compat::toast::sonner_close_attrs(&store.config);
        base.push(Attribute::new(
            "data-radix-toast-announce-exclude",
            compat_attrs.data_radix_toast_announce_exclude,
            None,
            false,
        ));
    }
    base.push(Attribute::new(
        "onfocus",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                has_focus.set(true);
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onblur",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                has_focus.set(false);
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                if let Some(id) = toast_id {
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

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {props.children}
        }
    }
}
