use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    overlay::{OverlayPortalSpec, PortalHost, render_overlay_portal},
    state::sync_signal,
};

use crate::combobox::{runtime::use_combobox_context, types::ComboboxPortalContext};

pub fn try_use_combobox_portal_context() -> Option<ComboboxPortalContext> {
    try_consume_context::<ComboboxPortalContext>()
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxPortalProps {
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
pub fn ComboboxPortal(props: ComboboxPortalProps) -> Element {
    let ctx = use_combobox_context();

    let container_host = props
        .container
        .filter(|s| !s.trim().is_empty())
        .map(PortalHost::named);
    let resolved_host = if props.disabled {
        PortalHost::inline()
    } else {
        monoxus_dom_foundation::foundation::config::use_portal_host_context(
            container_host.or(props.host),
            PortalHost::default(),
        )
    };

    let mut keep_mounted_sig = use_signal(|| props.keep_mounted);
    sync_signal(&mut keep_mounted_sig, props.keep_mounted);

    use_context_provider(|| ComboboxPortalContext {
        host: resolved_host.clone(),
        disabled: props.disabled,
        force_mount: props.force_mount,
        keep_mounted: keep_mounted_sig,
    });

    let portal_id = format!("{}-portal-root", ctx.runtime.current_content_id());
    let force_mount = props.force_mount || ctx.runtime.force_mount();

    render_overlay_portal(OverlayPortalSpec {
        portal_id,
        should_render: ctx.runtime.should_render_content() || props.keep_mounted,
        disabled: props.disabled,
        force_mount,
        host: resolved_host,
        emit_status_attrs: true,
        children: props.children,
    })
}
