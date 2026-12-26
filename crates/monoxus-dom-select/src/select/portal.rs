use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    overlay::{OverlayPortalSpec, PortalHost, render_overlay_portal},
    state::sync_signal,
};

use super::types::SelectContext;

#[derive(Clone, Debug, PartialEq)]
pub struct SelectPortalContext {
    pub host: PortalHost,
    pub disabled: bool,
    pub force_mount: bool,
    pub keep_mounted: Signal<bool>,
}

pub fn try_use_select_portal_context() -> Option<SelectPortalContext> {
    try_consume_context::<SelectPortalContext>()
}

#[derive(Clone, PartialEq, Props)]
pub struct SelectPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default, into)]
    pub container: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    pub children: Element,
}

#[component]
pub fn SelectPortal(props: SelectPortalProps) -> Element {
    let SelectPortalProps {
        host,
        container,
        disabled,
        force_mount,
        keep_mounted,
        children,
    } = props;
    let ctx = use_context::<SelectContext>();

    let container_host = container
        .filter(|s| !s.trim().is_empty())
        .map(PortalHost::named);
    let resolved_host = if disabled {
        PortalHost::inline()
    } else {
        monoxus_dom_foundation::foundation::config::use_portal_host_context(
            container_host.or(host),
            PortalHost::default(),
        )
    };

    let mut keep_mounted_sig = use_signal(|| keep_mounted);
    sync_signal(&mut keep_mounted_sig, keep_mounted);

    use_context_provider(|| SelectPortalContext {
        host: resolved_host.clone(),
        disabled,
        force_mount,
        keep_mounted: keep_mounted_sig,
    });

    let portal_id = format!("{}-portal-root", ctx.runtime.relationships().content_id());
    let is_force_mounted = force_mount || ctx.runtime.force_mount();

    render_overlay_portal(OverlayPortalSpec {
        portal_id,
        should_render: ctx.runtime.should_render_portal() || keep_mounted,
        disabled,
        force_mount: is_force_mounted,
        host: resolved_host,
        emit_status_attrs: true,
        children,
    })
}
