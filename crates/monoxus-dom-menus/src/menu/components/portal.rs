use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    overlay::{OverlayPortalSpec, PortalHost, render_overlay_portal},
    state::sync_signal,
};
use crate::menu::{MenuRootContext, MenuSurfaceRuntime};

/// Context selecting which surface owns the enclosing `Portal` (`Content` vs `SubContent`).
#[derive(Clone)]
pub struct MenuActivePortalSurface(pub MenuSurfaceRuntime);

/// Context provided by [`MenuPortal`] to descendant `Backdrop`/`Positioner`/`Popup` parts.
#[derive(Clone, Copy)]
pub struct MenuPortalContext {
    pub keep_mounted: Signal<bool>,
}

pub fn try_use_menu_portal_context() -> Option<MenuPortalContext> {
    try_consume_context::<MenuPortalContext>()
}

#[derive(Props, Clone, PartialEq)]
pub struct MenuPortalProps {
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

/// Portal wrapper mounting floating menu surfaces into [`PortalHost`] while preserving presence exit cycles.
#[component]
pub fn MenuPortal(props: MenuPortalProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let portal_surface = try_use_context::<MenuActivePortalSurface>()
        .map(|s| s.0)
        .unwrap_or_else(|| root.root_surface.clone());

    let pid = use_hook(|| format!("{}-portal", portal_surface.surface_key));
    let mut portal_id_sig = portal_surface.portal_id;
    sync_signal(&mut portal_id_sig, Some(pid.clone()));

    let mut keep_mounted_sig = use_signal(|| props.keep_mounted);
    sync_signal(&mut keep_mounted_sig, props.keep_mounted);
    use_context_provider(|| MenuPortalContext {
        keep_mounted: keep_mounted_sig,
    });

    let resolved_host = if props.disabled {
        PortalHost::inline()
    } else {
        monoxus_dom_foundation::foundation::config::use_portal_host_context(
            props.container.or(props.host),
            PortalHost::default(),
        )
    };

    render_overlay_portal(OverlayPortalSpec {
        portal_id: pid,
        should_render: portal_surface.should_render_content() || props.keep_mounted,
        disabled: props.disabled,
        force_mount: props.force_mount,
        host: resolved_host,
        emit_status_attrs: false,
        children: props.children,
    })
}
