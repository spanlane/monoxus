use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    config::use_portal_host_context,
    overlay::{OverlayPortalSpec, PortalHost, render_overlay_portal},
    state::sync_signal,
};
use crate::popover::components::PopoverContext;

#[derive(Clone, Copy)]
pub struct PopoverPortalContext {
    pub keep_mounted: Signal<bool>,
}

pub fn try_use_popover_portal_context() -> Option<PopoverPortalContext> {
    try_consume_context::<PopoverPortalContext>()
}

#[derive(Props, Clone, PartialEq)]
pub struct PopoverPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default)]
    pub container: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    pub children: Element,
}

#[component]
pub fn PopoverPortal(props: PopoverPortalProps) -> Element {
    let ctx = use_context::<PopoverContext>();
    let runtime = ctx.runtime.read().clone();
    let resolved_host =
        use_portal_host_context(props.container.or(props.host), PortalHost::default());

    let mut keep_mounted_sig = use_signal(|| props.keep_mounted);
    sync_signal(&mut keep_mounted_sig, props.keep_mounted);
    use_context_provider(|| PopoverPortalContext {
        keep_mounted: keep_mounted_sig,
    });

    render_overlay_portal(OverlayPortalSpec {
        portal_id: runtime.relationships().scope().qualify("portal"),
        should_render: runtime.should_render_portal() || props.keep_mounted,
        disabled: props.disabled,
        force_mount: props.force_mount,
        host: resolved_host,
        emit_status_attrs: false,
        children: props.children,
    })
}
