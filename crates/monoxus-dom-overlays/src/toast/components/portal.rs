use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    config::use_portal_host_context,
    overlay::{OverlayPortalSpec, PortalHost, render_overlay_portal},
};
use crate::toast::components::provider::use_toast_toaster_id;

static NEXT_TOAST_PORTAL_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Props, Clone, PartialEq)]
pub struct ToastPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub toaster_id: Option<String>,
    pub children: Element,
}

/// Overlay portal teleporting toast viewport content outside local overflow and stacking contexts.
#[component]
pub fn ToastPortal(props: ToastPortalProps) -> Element {
    let resolved_toaster_id = use_toast_toaster_id(props.toaster_id.as_deref());
    let resolved_host = use_portal_host_context(props.host, PortalHost::default());
    let seq = use_hook(|| NEXT_TOAST_PORTAL_ID.fetch_add(1, Ordering::Relaxed));
    let portal_id = props.id.unwrap_or_else(|| match resolved_toaster_id.as_deref() {
        Some(tid) => format!("monoxus-toast-portal-{tid}-{seq}"),
        None => format!("monoxus-toast-portal-{seq}"),
    });

    render_overlay_portal(OverlayPortalSpec {
        portal_id,
        should_render: true,
        disabled: props.disabled,
        force_mount: props.force_mount,
        host: resolved_host,
        emit_status_attrs: false,
        children: props.children,
    })
}
