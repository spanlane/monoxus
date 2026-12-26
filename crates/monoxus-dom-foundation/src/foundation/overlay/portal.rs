use dioxus::prelude::*;

pub use ui_sdk::foundation::overlay::portal::*;

/// Reactive signal provided by [`render_overlay_portal`] indicating whether the enclosing
/// portal has completed DOM teleportation to its target host (or requires no teleportation
/// because it is not rendering, disabled, or inline).
#[derive(Clone, Copy, PartialEq)]
pub struct PortalTeleportedSignal(pub Signal<bool>);

/// Plain Rust specification for [`render_overlay_portal`] (zero internal `#[component]` overhead,
/// compliant with `Dioxus #5894`).
#[doc(hidden)]
pub struct OverlayPortalSpec {
    pub portal_id: String,
    pub should_render: bool,
    pub disabled: bool,
    pub force_mount: bool,
    pub host: PortalHost,
    /// When `true`, also emits `data-portal-disabled` and `data-portal-teleported` (`Select`/`Combobox`).
    pub emit_status_attrs: bool,
    pub children: Element,
}

/// Plain Rust render helper unifying all `*Portal` components (`PRT-1`..`PRT-7`), calling
/// [`super::use_portal_teleport`] unconditionally and emitting `data-portal-anchor`,
/// `data-portal-host`, and optional `data-portal-disabled` / `data-portal-teleported`.
#[doc(hidden)]
pub fn render_overlay_portal(spec: OverlayPortalSpec) -> Element {
    let effective_host = if spec.disabled {
        PortalHost::inline()
    } else {
        spec.host
    };
    let effective_render = spec.should_render || spec.force_mount;
    let host_attr = effective_host.host_attr_value();
    let is_teleported = !spec.disabled && !effective_host.is_inline();

    let portal_teleported = super::use_portal_teleport(
        spec.portal_id.clone(),
        effective_render,
        spec.disabled,
        &effective_host,
    );
    use_context_provider(|| PortalTeleportedSignal(portal_teleported));

    let disabled_attr =
        spec.emit_status_attrs
            .then_some(if spec.disabled { "true" } else { "false" });
    let teleported_attr =
        spec.emit_status_attrs
            .then_some(if is_teleported { "true" } else { "false" });
    let active_dir = crate::foundation::shared::use_active_direction_context().map(|d| d.as_str());

    // Emit a phrasing `<span>` (not flow `<div>`) for the permanent `data-portal-anchor`
    // wrapper so portals nested inside `<p>` (e.g. inline `PreviewCard` / `Tooltip` / `Popover`)
    // remain valid HTML5 phrasing content (§4.4.1 / §3.2.5.2.5) and do not auto-close `<p>`
    // during SSR HTML parsing (`HydrationMismatch`).
    rsx! {
        span {
            style: "display: contents;",
            "data-portal-anchor": "",
            if effective_render {
                div {
                    id: "{spec.portal_id}",
                    dir: active_dir,
                    style: "display: contents;",
                    "data-portal-host": "{host_attr}",
                    "data-portal-disabled": disabled_attr,
                    "data-portal-teleported": teleported_attr,
                    {spec.children}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::core::VirtualDom;
    use dioxus::prelude::*;

    use super::{OverlayPortalSpec, PortalHost, PortalTeleportedSignal, render_overlay_portal};

    #[test]
    fn closed_portal_anchor_uses_phrasing_span_template_root() {
        fn app() -> Element {
            render_overlay_portal(OverlayPortalSpec {
                portal_id: "test-portal-id".to_string(),
                should_render: false,
                disabled: false,
                force_mount: false,
                host: PortalHost::default(),
                emit_status_attrs: false,
                children: rsx! { div { "Popup" } },
            })
        }

        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();

        let template = dom
            .get_scope(dioxus::core::ScopeId::APP)
            .expect("app scope must exist")
            .root_node()
            .template();
        let root_el = (0..template.decoded_ops().len())
            .find_map(|op| template.static_element(op))
            .expect("render_overlay_portal must emit a static root template element");
        assert_eq!(
            root_el.tag(),
            "span",
            "data-portal-anchor must use phrasing <span> so inline <p> SSR does not auto-close <p>"
        );
        assert_eq!(
            root_el.attribute_value(("data-portal-anchor", None)),
            Some(""),
            "portal anchor must keep data-portal-anchor marker"
        );
        assert_eq!(
            root_el.attribute_value(("style", None)),
            Some("display: contents;"),
            "portal anchor must preserve display: contents"
        );
    }

    #[test]
    fn portal_teleported_signal_is_true_when_inline_or_disabled_and_gates_when_teleporting() {
        #[derive(Clone, PartialEq, Props)]
        struct ProbeProps {
            log: Rc<RefCell<Vec<bool>>>,
        }

        #[component]
        fn Probe(props: ProbeProps) -> Element {
            let sig = use_context::<PortalTeleportedSignal>();
            let val = *sig.0.read();
            props.log.borrow_mut().push(val);
            rsx! { div { "probe" } }
        }

        // Case 1: Inline host -> immediately true during initial render (no teleport pending).
        let inline_log = Rc::new(RefCell::new(Vec::new()));
        let inline_log_c = Rc::clone(&inline_log);
        let mut inline_dom = VirtualDom::new_with_props(
            |log: Rc<RefCell<Vec<bool>>>| {
                render_overlay_portal(OverlayPortalSpec {
                    portal_id: "inline-portal".to_string(),
                    should_render: true,
                    disabled: false,
                    force_mount: false,
                    host: PortalHost::inline(),
                    emit_status_attrs: false,
                    children: rsx! { Probe { log } },
                })
            },
            inline_log_c,
        );
        inline_dom.rebuild_in_place();
        assert_eq!(
            *inline_log.borrow(),
            vec![true],
            "inline portal must report PortalTeleportedSignal(true) immediately"
        );

        // Case 2: Disabled portal -> immediately true during initial render.
        let disabled_log = Rc::new(RefCell::new(Vec::new()));
        let disabled_log_c = Rc::clone(&disabled_log);
        let mut disabled_dom = VirtualDom::new_with_props(
            |log: Rc<RefCell<Vec<bool>>>| {
                render_overlay_portal(OverlayPortalSpec {
                    portal_id: "disabled-portal".to_string(),
                    should_render: true,
                    disabled: true,
                    force_mount: false,
                    host: PortalHost::default(),
                    emit_status_attrs: false,
                    children: rsx! { Probe { log } },
                })
            },
            disabled_log_c,
        );
        disabled_dom.rebuild_in_place();
        assert_eq!(
            *disabled_log.borrow(),
            vec![true],
            "disabled portal must report PortalTeleportedSignal(true) immediately"
        );

        // Case 3: Active teleporting portal -> starts false during initial render,
        // then flips to true after use_portal_teleport's use_effect runs.
        let teleport_log = Rc::new(RefCell::new(Vec::new()));
        let teleport_log_c = Rc::clone(&teleport_log);
        let mut teleport_dom = VirtualDom::new_with_props(
            |log: Rc<RefCell<Vec<bool>>>| {
                render_overlay_portal(OverlayPortalSpec {
                    portal_id: "active-portal".to_string(),
                    should_render: true,
                    disabled: false,
                    force_mount: false,
                    host: PortalHost::default(),
                    emit_status_attrs: false,
                    children: rsx! { Probe { log } },
                })
            },
            teleport_log_c,
        );
        teleport_dom.rebuild_in_place();
        // Rebuild runs effects synchronously in VirtualDom::rebuild_in_place; render_immediate
        // flushes the signal update caused by use_effect flipping teleported -> true.
        assert_eq!(
            teleport_log.borrow().first().copied(),
            Some(false),
            "teleporting portal must report PortalTeleportedSignal(false) during initial render before teleport completes"
        );
        teleport_dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(
            teleport_log.borrow().last().copied(),
            Some(true),
            "teleporting portal must flip PortalTeleportedSignal to true after use_portal_teleport effect runs"
        );
    }
}
