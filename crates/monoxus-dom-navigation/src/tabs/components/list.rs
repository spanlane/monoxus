use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

use monoxus_dom_foundation::foundation::{
    browser::{ResizeObserverBox, start_resize_monitor},
    compose::{collect_user_attrs, merge_props, push_bool_data_attr},
    overlay::use_watcher_slot,
};

use super::{TabsContext, select_tab_with_dom_edges};

#[derive(Clone, PartialEq, Props)]
pub struct TabsListProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default)]
    pub activate_on_focus: Option<bool>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn TabsList(props: TabsListProps) -> Element {
    let TabsListProps {
        id,
        class,
        style,
        loop_focus,
        activate_on_focus,
        child,
        attributes,
        children,
    } = props;
    let ctx = use_context::<TabsContext>();
    let list_attrs = ctx.runtime.list();
    let list_id = id.unwrap_or_else(|| list_attrs.id().to_string());

    ctx.runtime.set_loop_focus(loop_focus);
    ctx.runtime.set_activate_on_focus(activate_on_focus);
    ctx.runtime.set_list_dom_id(&list_id);

    let resize_guard = use_watcher_slot();
    let rt_for_resize = ctx.runtime.clone();
    let list_id_for_resize = list_id.clone();
    use_effect(use_reactive(&list_id_for_resize, move |lid| {
        resize_guard.clear();
        let rt_cb = rt_for_resize.clone();
        resize_guard.replace(start_resize_monitor(
            &lid,
            ResizeObserverBox::BorderBox,
            move |_| {
                rt_cb.bump_indicator_revision();
            },
        ));
    }));

    let runtime = ctx.runtime.clone();
    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new("id", list_id, None, false));
    base.push(Attribute::new("role", list_attrs.role(), None, false));
    base.push(Attribute::new(
        "aria-orientation",
        list_attrs.aria_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        list_attrs.data_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-activation-direction",
        list_attrs.data_activation_direction(),
        None,
        false,
    ));
    push_bool_data_attr(&mut base, "data-disabled", list_attrs.is_disabled());
    base.push(Attribute::new("tabindex", "-1", None, false));
    base.push(Attribute::new(
        "onkeydown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if runtime.tabs().is_disabled() {
                    return;
                }
                let kb_evt: KeyboardEvent = evt.map(|d| KeyboardData::from(d));
                if !kb_evt.default_action_enabled() {
                    return;
                }
                let automatic = runtime.effective_activation_mode_peek().is_automatic();
                let rt = runtime.clone();
                runtime.roving().handle_keydown(
                    None,
                    &kb_evt,
                    Some(|next_val: &str| {
                        if automatic {
                            let _ = select_tab_with_dom_edges(
                                &rt,
                                next_val,
                                ChangeContext::new(ChangeReason::TabChange, ChangeSource::Keyboard),
                            );
                        }
                    }),
                );
            })
            .erase(),
        ),
        None,
        false,
    ));

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}
