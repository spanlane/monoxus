use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_event_handler},
    config::use_portal_host_context,
    overlay::{OverlayPortalSpec, PortalHost, render_overlay_portal},
};

use super::super::runtime::{NavigationMenuContext, update_signal_if_changed};

/// Context provided by `NavigationMenuPortal` to descendant `NavigationMenuPositioner` parts.
#[derive(Clone, Copy, PartialEq)]
pub struct NavigationMenuPortalContext {
    pub keep_mounted: Signal<bool>,
}

impl NavigationMenuPortalContext {
    pub fn keep_mounted(&self) -> bool {
        *self.keep_mounted.read()
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuPortalProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default, into)]
    pub container: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn NavigationMenuPortal(props: NavigationMenuPortalProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let effective_keep = props.keep_mounted || props.force_mount;

    let keep_mounted_sig = use_signal(|| effective_keep);
    update_signal_if_changed(keep_mounted_sig, effective_keep);
    use_context_provider(|| NavigationMenuPortalContext {
        keep_mounted: keep_mounted_sig,
    });

    let portal_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.relationships.portal_id().to_owned());

    ctx.register_portal(portal_id.clone());
    let drop_ctx = ctx.clone();
    let drop_portal_id = portal_id.clone();
    use_drop(move || {
        drop_ctx.unregister_portal(&drop_portal_id);
    });

    let explicit_host = props
        .host
        .clone()
        .or_else(|| props.container.clone().map(PortalHost::named));
    let resolved_host = use_portal_host_context(explicit_host, PortalHost::default());

    let mounted = ctx.is_popup_mounted();
    let should_render = mounted || effective_keep;

    let portal_children = if props.child.is_some()
        || props.class.is_some()
        || props.style.is_some()
        || !props.attributes.is_empty()
        || props.on_mounted.is_some()
    {
        let mut user = collect_user_attrs(props.class, props.style, props.attributes);
        push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
        let merged = merge_props(Vec::new(), user);
        if let Some(child) = props.child {
            child.call(merged)
        } else {
            rsx! {
                div {
                    ..merged,
                    {props.children}
                }
            }
        }
    } else {
        props.children
    };

    render_overlay_portal(OverlayPortalSpec {
        portal_id,
        should_render,
        disabled: props.disabled,
        force_mount: effective_keep,
        host: resolved_host,
        emit_status_attrs: false,
        children: portal_children,
    })
}
