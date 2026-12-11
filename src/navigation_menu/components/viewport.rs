use dioxus::prelude::*;

use crate::foundation::{
    browser::spawn_root_task,
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    overlay::{use_presence, use_watcher_slot},
};

use super::{
    super::{
        runtime::{
            NavigationMenuContext, measure_viewport_offset_size, start_offset_resize_observer,
        },
        types::NavigationMenuViewportSize,
    },
    content::{NavigationMenuContentImplSpec, render_navigation_menu_content_impl},
};

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuViewportProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

fn cancel_instant_frame(
    mut gen_slot: CopyValue<u64>,
    mut guard_slot: CopyValue<Option<oxidase::frame::FrameRequestGuard>>,
) {
    let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
    let _ = guard_slot.try_write().map(|mut g| g.take());
}

fn commit_measured_size(
    cid: &str,
    mut size: Signal<Option<NavigationMenuViewportSize>>,
    mut instant_open: Signal<bool>,
) {
    let Some(measured) = measure_viewport_offset_size(cid) else {
        return;
    };
    if measured.width <= 0.0 && measured.height <= 0.0 {
        return;
    }
    let Ok(prev) = size.try_peek().map(|cur| *cur) else {
        return;
    };
    if prev == Some(measured) {
        return;
    }
    let was_unmeasured = prev.is_none();
    if let Ok(mut w) = size.try_write() {
        *w = Some(measured);
    }
    if was_unmeasured
        && instant_open.try_peek().is_ok_and(|v| !*v)
        && let Ok(mut w) = instant_open.try_write()
    {
        *w = true;
    }
}

#[component]
pub fn NavigationMenuViewport(props: NavigationMenuViewportProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let viewport_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.relationships.viewport_id().to_owned());

    ctx.register_viewport(viewport_id.clone());

    let current_val = ctx.current_value();
    let previous_val = ctx.previous_value_str();
    let is_open = !current_val.is_empty();
    let desired_present = props.force_mount || is_open;

    let mut size = use_signal(|| None::<NavigationMenuViewportSize>);
    let mut instant_open = use_signal(|| false);
    let content_mount_rev = use_signal(|| 0_u64);
    let instant_frame_gen = use_hook(|| CopyValue::new(0_u64));
    let instant_frame_guard =
        use_hook(|| CopyValue::new(Option::<oxidase::frame::FrameRequestGuard>::None));
    let measure_gen = use_hook(|| CopyValue::new(0_u64));
    let mut active_cid_slot = use_hook(|| CopyValue::new(Option::<String>::None));
    let mut prev_is_open = use_hook(|| CopyValue::new(is_open));
    let mut reopened_from_exit = use_hook(|| CopyValue::new(false));

    let drop_ctx = ctx.clone();
    let drop_vp_id = viewport_id.clone();
    use_drop(move || {
        cancel_instant_frame(instant_frame_gen, instant_frame_guard);
        drop_ctx.unregister_viewport(&drop_vp_id);
    });

    let on_presence_complete = use_hook(move || {
        EventHandler::new(move |open: bool| {
            if !open {
                cancel_instant_frame(instant_frame_gen, instant_frame_guard);
                if instant_open.try_peek().is_ok_and(|v| *v)
                    && let Ok(mut w) = instant_open.try_write()
                {
                    *w = false;
                }
                if size.try_peek().is_ok_and(|s| s.is_some())
                    && let Ok(mut w) = size.try_write()
                {
                    *w = None;
                }
                let _ = reopened_from_exit.try_write().map(|mut w| *w = false);
            }
        })
    });
    let presence = use_presence(
        desired_present,
        &viewport_id,
        true,
        Some(on_presence_complete),
    );
    let resize_guard = use_watcher_slot();

    let should_render = desired_present || presence.should_render();
    let active_content_value = if is_open { current_val } else { previous_val };

    let entries = ctx.viewport_contents.read().clone();
    let active_content_id = if !active_content_value.is_empty() {
        entries
            .iter()
            .find(|(v, _)| v == &active_content_value)
            .map(|(_, data)| data.content_id.clone())
    } else {
        None
    };

    if active_cid_slot
        .try_read()
        .is_ok_and(|cur| *cur != active_content_id)
        && let Ok(mut w) = active_cid_slot.try_write()
    {
        *w = active_content_id.clone();
    }

    let on_content_mounted = use_hook(move || {
        let mut rev_sig = content_mount_rev;
        Callback::new(move |mounted_cid: String| {
            let is_active_cid = active_cid_slot
                .try_read()
                .is_ok_and(|cur| cur.as_deref() == Some(mounted_cid.as_str()));
            if !is_active_cid {
                return;
            }
            commit_measured_size(&mounted_cid, size, instant_open);
            if let Ok(mut w) = rev_sig.try_write() {
                *w = w.wrapping_add(1);
            }
        })
    });

    let mount_rev = *content_mount_rev.read();
    let ctx_alive = ctx.clone();
    use_effect(use_reactive(
        (&should_render, &active_content_id, &mount_rev),
        move |(render, cid_opt, _rev)| {
            resize_guard.clear();
            let mut gen_slot = measure_gen;
            let expected_gen = gen_slot
                .try_write()
                .map(|mut g| {
                    *g = g.wrapping_add(1);
                    *g
                })
                .unwrap_or(0);
            if !render {
                cancel_instant_frame(instant_frame_gen, instant_frame_guard);
                if instant_open.try_peek().is_ok_and(|v| *v)
                    && let Ok(mut w) = instant_open.try_write()
                {
                    *w = false;
                }
                if size.try_peek().is_ok_and(|s| s.is_some())
                    && let Ok(mut w) = size.try_write()
                {
                    *w = None;
                }
                let _ = reopened_from_exit.try_write().map(|mut w| *w = false);
                return;
            }
            let Some(cid) = cid_opt else {
                return;
            };
            let measure_now = {
                let cid = cid.clone();
                move || {
                    commit_measured_size(&cid, size, instant_open);
                }
            };
            measure_now();

            let measure_next = measure_now.clone();
            let alive_ref = ctx_alive.clone();
            let gen_check = measure_gen;
            spawn_root_task(async move {
                let _ = oxidase::frame::next_frame().await;
                if alive_ref.is_alive()
                    && gen_check.try_read().is_ok_and(|g| *g == expected_gen)
                {
                    measure_next();
                }
            });

            resize_guard.replace(start_offset_resize_observer(&cid, measure_now));
        },
    ));

    let is_instant = *instant_open.read();
    let ctx_for_instant = ctx.clone();
    use_effect(use_reactive((&is_instant,), move |(instant,)| {
        cancel_instant_frame(instant_frame_gen, instant_frame_guard);
        if !instant {
            return;
        }
        let expected_gen = instant_frame_gen.try_read().map(|g| *g).unwrap_or(0);
        let alive_ref = ctx_for_instant.clone();
        let runtime = dioxus::core::Runtime::try_current();
        let mut instant_sig = instant_open;
        let gen_slot = instant_frame_gen;
        let mut guard_slot = instant_frame_guard;
        match oxidase::frame::request_next_frame(move |_| {
            let _rt_guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            if !alive_ref.is_alive() {
                return;
            }
            if gen_slot.try_read().is_ok_and(|g| *g != expected_gen) {
                return;
            }
            let _ = guard_slot.try_write().map(|mut g| g.take());
            if instant_sig.try_peek().is_ok_and(|v| *v)
                && let Ok(mut w) = instant_sig.try_write()
            {
                *w = false;
            }
        }) {
            Ok(guard) => {
                let mut slot = instant_frame_guard;
                if let Ok(mut w) = slot.try_write() {
                    *w = Some(guard);
                }
            }
            Err(_) => {
                if instant_sig.try_peek().is_ok_and(|v| *v)
                    && let Ok(mut w) = instant_sig.try_write()
                {
                    *w = false;
                }
            }
        }
    }));

    let was_open = prev_is_open.try_read().map(|v| *v).unwrap_or(is_open);
    if was_open != is_open {
        let _ = prev_is_open.try_write().map(|mut w| *w = is_open);
        let had_size = size.try_peek().is_ok_and(|s| s.is_some());
        if is_open && had_size && !is_instant {
            let _ = reopened_from_exit.try_write().map(|mut w| *w = true);
        } else if !is_open {
            let _ = reopened_from_exit.try_write().map(|mut w| *w = false);
        }
    }

    if !should_render {
        return rsx! {};
    }

    let current_size = *size.read();
    let has_size = current_size.is_some();
    let vp_attrs = ctx.viewport_attributes(is_open, current_size, Some(viewport_id), None);

    let on_pointer_enter = {
        let ctx = ctx.clone();
        EventHandler::new(move |_: PointerEvent| {
            ctx.on_content_enter();
        })
    };

    let on_pointer_leave = {
        let ctx = ctx.clone();
        EventHandler::new(move |evt: PointerEvent| {
            if evt.pointer_type() != "mouse" {
                return;
            }
            if ctx.active_item_open_on_hover() {
                ctx.on_content_leave(ctx.active_item_open_on_hover_opt());
            }
        })
    };

    let base_style = {
        let raw = vp_attrs.style().trim();
        let vars_only = raw
            .strip_prefix("pointer-events: none;")
            .map(str::trim)
            .unwrap_or(raw);
        let vis = if has_size {
            "visibility: visible;"
        } else {
            "visibility: hidden;"
        };
        let pe = if !has_size || (!is_open && ctx.is_root_menu) {
            "pointer-events: none;"
        } else {
            "pointer-events: auto;"
        };
        if vars_only.is_empty() {
            format!("{vis} {pe}")
        } else {
            format!("{vis} {pe} {vars_only}")
        }
    };

    let suppress_starting_style = reopened_from_exit.try_read().map(|v| *v).unwrap_or(false);
    let data_starting_style = if !suppress_starting_style
        && (presence.data_starting_style().is_some() || (is_open && (!has_size || is_instant)))
    {
        Some("")
    } else {
        None
    };
    let data_instant = (is_open && (!has_size || is_instant)).then_some("");

    let mut base = Vec::with_capacity(11);
    base.push(Attribute::new("id", vp_attrs.id().to_owned(), None, false));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new(
        "data-state",
        vp_attrs.data_state().as_str(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        vp_attrs.data_orientation(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-starting-style", data_starting_style);
    push_attr_opt(&mut base, "data-ending-style", presence.data_ending_style());
    push_attr_opt(&mut base, "data-instant", data_instant);
    base.push(Attribute::new(
        "data-monoxus-navigation-menu-viewport",
        vp_attrs.data_monoxus_navigation_menu_viewport(),
        None,
        false,
    ));
    push_event_handler::<PointerData>(&mut base, "onpointerenter", Some(on_pointer_enter));
    push_event_handler::<PointerData>(&mut base, "onpointerleave", Some(on_pointer_leave));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    let combined_children = rsx! {
        {props.children}
        for (val, _) in entries.into_iter() {
            NavigationMenuViewportItem {
                key: "{val}",
                value: val.clone(),
                is_item_open: is_open && active_content_value == val,
                is_active: active_content_value == val,
                on_content_mounted: on_content_mounted,
            }
        }
    };

    rsx! {
        div {
            ..merged,
            {combined_children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
struct NavigationMenuViewportItemProps {
    value: String,
    is_active: bool,
    is_item_open: bool,
    on_content_mounted: Callback<String>,
}

#[component]
fn NavigationMenuViewportItem(props: NavigationMenuViewportItemProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let entry_opt = ctx
        .viewport_contents
        .read()
        .iter()
        .find(|(v, _)| v == &props.value)
        .map(|(_, data)| data.clone());

    let content_id = entry_opt
        .as_ref()
        .map(|e| e.content_id.clone())
        .unwrap_or_else(|| ctx.relationships.content_id(&props.value));
    let desired_present = entry_opt
        .as_ref()
        .is_some_and(|e| e.force_mount || props.is_active);
    let presence = use_presence(desired_present, &content_id, true, None);

    let Some(entry) = entry_opt else {
        return rsx! {};
    };
    let active = desired_present || presence.should_render();

    let mounted_cb = props.on_content_mounted;
    let mounted_cid = entry.content_id.clone();
    let internal_on_mounted = EventHandler::new(move |_: MountedEvent| {
        mounted_cb.call(mounted_cid.clone());
    });

    render_navigation_menu_content_impl(
        &ctx,
        NavigationMenuContentImplSpec {
            active,
            value: entry.value,
            content_id: entry.content_id,
            trigger_id: entry.trigger_id,
            focus_proxy_id: entry.focus_proxy_id,
            item_state: entry.item_state,
            is_open: props.is_item_open,
            inline_mode: false,
            data_starting_style: presence.data_starting_style(),
            data_ending_style: presence.data_ending_style(),
            class: entry.class,
            style: entry.style,
            on_escape_key_down: entry.on_escape_key_down,
            on_pointer_down_outside: entry.on_pointer_down_outside,
            on_focus_outside: entry.on_focus_outside,
            on_interact_outside: entry.on_interact_outside,
            escape_keydown_behavior: entry.escape_keydown_behavior,
            interact_outside_behavior: entry.interact_outside_behavior,
            child: entry.child,
            on_mounted: entry.on_mounted,
            internal_on_mounted: Some(internal_on_mounted),
            attributes: entry.attributes,
            children: entry.children,
        },
    )
}
