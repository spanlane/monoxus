use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr, push_event_handler,
    },
    overlay::use_popup_viewport,
};

use super::PreviewCardRootContext;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewCardViewportProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn PreviewCardViewport(props: PreviewCardViewportProps) -> Element {
    let PreviewCardViewportProps {
        id,
        class,
        style,
        child,
        on_mounted,
        attributes,
        children,
    } = props;

    let ctx = use_context::<PreviewCardRootContext>();
    let runtime = ctx.runtime.read().clone();

    let viewport = runtime.viewport();
    let viewport_id = id.unwrap_or_else(|| viewport.id().to_string());
    let data_state = viewport.data_state().as_str();
    let activation_direction = runtime.activation_direction();
    let is_open = runtime.is_open();
    let is_present = runtime.should_render_content() && !runtime.is_presence_hidden();

    let vp = use_popup_viewport(
        &viewport_id,
        is_open,
        is_present,
        runtime.content_key(),
        runtime.auto_resize().previous_size(),
    );

    runtime.register_viewport_ids(vp.current_id.clone(), vp.previous_id.clone());
    runtime.set_viewport_transitioning(vp.is_transitioning);

    let rt_drop = runtime.clone();
    use_drop(move || {
        rt_drop.set_viewport_transitioning(false);
        rt_drop.unregister_viewport_ids();
    });

    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new("id", viewport_id, None, false));
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", viewport.data_open());
    push_bool_data_attr(&mut base, "data-closed", viewport.data_closed());
    push_attr_opt(&mut base, "data-activation-direction", activation_direction);
    push_bool_data_attr(&mut base, "data-transitioning", vp.is_transitioning);
    push_attr_opt(&mut base, "data-instant", runtime.data_instant());
    base.push(Attribute::new(
        "data-monoxus-preview-card-viewport",
        viewport.data_monoxus_preview_card_viewport(),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            if vp.show_previous {
                for k in [&vp.content_key] {
                    div {
                        key: "prev-{k}",
                        id: "{vp.previous_id}",
                        "data-previous": "",
                        "inert": true,
                        aria_hidden: "true",
                        "data-ending-style": vp.previous_ending_style,
                        style: "{vp.previous_style}",
                    }
                }
            }
            for k in [&vp.content_key] {
                div {
                    key: "{k}",
                    id: "{vp.current_id}",
                    "data-current": "",
                    "data-starting-style": vp.current_starting_style,
                    {children.clone()}
                }
            }
        }
    }
}
