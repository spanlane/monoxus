use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use crate::foundation::compose::{collect_user_attrs, merge_props};
use crate::toast::attrs::ToastCloseAttrs;
use crate::toast::components::{provider::use_toast_toaster_id, viewport::ToastViewportContext};
use crate::toast::runtime::{default_fallback_viewport_id, toast, toast_store_signal};
use crate::toast::types::ToastId;

#[derive(Props, Clone, PartialEq)]
pub struct ToastCloseProps {
    #[props(default)]
    pub toast_id: Option<ToastId>,
    /// Optional toaster isolation identifier (`None` inherits from enclosing viewport/provider).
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

/// Accessible dismiss trigger button excluded from live region speech synthesis.
#[component]
pub fn ToastClose(props: ToastCloseProps) -> Element {
    let resolved_toaster_id = use_toast_toaster_id(props.toaster_id.as_deref());
    let fallback_vp = try_use_context::<ToastViewportContext>()
        .map(|ctx| ctx.viewport_id.read().clone())
        .unwrap_or_else(|| default_fallback_viewport_id(resolved_toaster_id.as_deref()));
    let store_sig = toast_store_signal(resolved_toaster_id.as_deref());
    let store = store_sig.read();
    let attrs = ToastCloseAttrs::new(&store.config);
    let label = props.aria_label.unwrap_or(attrs.aria_label);
    let toast_id = props.toast_id;

    let mut base = Vec::with_capacity(5);
    base.push(Attribute::new("type", attrs.r#type, None, false));
    base.push(Attribute::new("aria-label", label, None, false));
    base.push(Attribute::new("data-close-button", "", None, false));
    base.push(Attribute::new(
        "data-radix-toast-announce-exclude",
        attrs.data_radix_toast_announce_exclude,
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
