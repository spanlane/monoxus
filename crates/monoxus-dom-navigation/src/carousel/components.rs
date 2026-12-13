use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::keyboard_types::Modifiers;
use dioxus::prelude::*;
use oxidase::WatcherGuard;
use ui_sdk::carousel::{
    CarouselChangeReason, CarouselKeyIntent, CarouselOptions, CarouselOrientation,
    CarouselPauseCause,
};
use ui_sdk::kernel::KeyModifiers;

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    browser::{ResizeObserverBox, is_focus_within_element, start_resize_monitor},
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    keyboard::{is_ime_composing_key, translate_nav_key},
    shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
};

use super::runtime::{CarouselApi, use_carousel, use_carousel_runtime};

#[derive(Clone, Copy)]
struct CarouselViewportPresent;

#[derive(Clone, PartialEq)]
struct CarouselLayoutWatchKey {
    viewport_id: String,
    content_id: String,
    slide_count: usize,
    orientation: CarouselOrientation,
    direction: Direction,
    disabled: bool,
    mounted_rev: u64,
}

#[derive(Clone, PartialEq)]
struct CarouselItemResizeWatchKey {
    item_id: String,
    disabled: bool,
    mounted_rev: u64,
}

const KEEPS_ARROWS_SELECTOR: &str = concat!(
    "input, textarea, select, [contenteditable], ",
    r#"[role="slider"], [role="spinbutton"], [role="listbox"], [role="grid"], "#,
    r#"[role="tablist"], [role="menu"], [role="menubar"], [role="radiogroup"], "#,
    r#"[role="tree"], [role="toolbar"]"#,
);

fn translate_key_modifiers(modifiers: Modifiers) -> KeyModifiers {
    KeyModifiers {
        shift: modifiers.contains(Modifiers::SHIFT),
        ctrl: modifiers.contains(Modifiers::CONTROL),
        alt: modifiers.contains(Modifiers::ALT),
        meta: modifiers.contains(Modifiers::META),
    }
}

fn active_element_keeps_arrows() -> bool {
    oxidase::dom::Document::current()
        .and_then(|doc| doc.active_element())
        .is_some_and(|el| el.closest(KEEPS_ARROWS_SELECTOR).is_some())
}

fn is_focus_within_play_toggle(api: CarouselApi) -> bool {
    let toggle_id = api.play_toggle_id();
    if toggle_id.is_empty() {
        return false;
    }
    is_focus_within_element(&toggle_id)
}

fn use_carousel_autoplay(api: CarouselApi, root_id: &str) {
    let mut autoplay_gen = use_hook(|| CopyValue::new(0u64));
    let mut remaining_ms = use_hook(|| CopyValue::new(None::<f64>));
    let mut started_at_ms = use_hook(|| CopyValue::new(None::<f64>));
    let mut last_active_index = use_hook(|| CopyValue::new(api.peek_snapshot_values().0));
    let mut last_interval_ms = use_hook(|| CopyValue::new(5000u32));

    // Cross-host document visibility observer -> CarouselPauseCause::Hidden.
    let mut visibility_guard: CopyValue<Option<WatcherGuard>> = use_hook(|| {
        let runtime_weak =
            dioxus::core::Runtime::try_current().map(|rt| Rc::downgrade(&rt));
        let scope_id = dioxus::core::Runtime::try_current()
            .as_ref()
            .and_then(|rt| rt.try_current_scope_id());
        let guard = oxidase::dom::observer::observe_visibility_change(move |visibility| {
            let hidden = !visibility.is_visible();
            let apply = || {
                api.set_pause_cause(CarouselPauseCause::Hidden, hidden);
            };
            if let Some(rt) = runtime_weak.as_ref().and_then(|w| w.upgrade()) {
                let scope = scope_id.unwrap_or(dioxus::core::ScopeId::ROOT);
                rt.in_scope(scope, apply);
            } else if runtime_weak.is_none() {
                apply();
            }
        })
        .ok();
        CopyValue::new(guard)
    });

    // Progressive enhancement on wasm32: prefers-reduced-motion & IntersectionObserver.
    #[cfg(target_arch = "wasm32")]
    {
        let mut reduced_checked = use_hook(|| CopyValue::new(false));
        use_effect(move || {
            if *reduced_checked.peek() {
                return;
            }
            reduced_checked.set(true);
            spawn(async move {
                let mut eval = dioxus::document::eval(
                    r#"dioxus.send(Boolean(typeof window !== "undefined" && window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches));"#,
                );
                if let Ok(true) = eval.recv::<bool>().await {
                    api.set_reduced_motion(true);
                }
            });
        });

        let mut intersection_eval: CopyValue<Option<dioxus::document::Eval>> =
            use_hook(|| CopyValue::new(None));
        let observed_root_id = root_id.to_owned();
        use_effect(use_reactive((&observed_root_id,), move |(target_id,)| {
            if let Some(prev) = intersection_eval
                .try_write()
                .ok()
                .and_then(|mut slot| slot.take())
            {
                let _ = prev.send(true);
            }
            let Ok(encoded_id) = oxidase::serde_json::to_string(&target_id) else {
                return;
            };
            let script = format!(
                r#"(async () => {{
                    if (typeof document === "undefined" || typeof IntersectionObserver === "undefined") return;
                    const el = document.getElementById({encoded_id});
                    if (!el) return;
                    const obs = new IntersectionObserver((entries) => {{
                        const entry = entries[entries.length - 1];
                        if (entry) dioxus.send(Boolean(entry.isIntersecting));
                    }}, {{ threshold: 0 }});
                    obs.observe(el);
                    try {{
                        await dioxus.recv();
                    }} finally {{
                        obs.disconnect();
                    }}
                }})();"#
            );
            let eval_handle = dioxus::document::eval(&script);
            intersection_eval.set(Some(eval_handle));
            let mut recv_eval = eval_handle;
            spawn(async move {
                while let Ok(is_intersecting) = recv_eval.recv::<bool>().await {
                    api.set_pause_cause(CarouselPauseCause::Offscreen, !is_intersecting);
                }
            });
        }));

        use_drop(move || {
            if let Some(prev) = intersection_eval
                .try_write()
                .ok()
                .and_then(|mut slot| slot.take())
            {
                let _ = prev.send(true);
            }
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = root_id;

    // Generation-guarded autoplay timer loop with remaining-time pause tracking.
    use_effect(move || {
        let playing = api.is_playing();
        let paused = api.is_paused();
        let disabled = api.is_disabled();
        let active_index = api.active_index();
        let snap_count = api.snap_count();
        let interval_ms = api.options().interval_ms;

        let next_gen = autoplay_gen.peek().wrapping_add(1);
        autoplay_gen.set(next_gen);

        if disabled || !playing || snap_count <= 1 {
            remaining_ms.set(None);
            started_at_ms.set(None);
            last_active_index.set(active_index);
            last_interval_ms.set(interval_ms);
            return;
        }

        if active_index != *last_active_index.peek() || interval_ms != *last_interval_ms.peek() {
            remaining_ms.set(None);
            started_at_ms.set(None);
            last_active_index.set(active_index);
            last_interval_ms.set(interval_ms);
        }

        if paused {
            let prev_started = *started_at_ms.peek();
            if let Some(started) = prev_started {
                started_at_ms.set(None);
                let elapsed = (oxidase::time::monotonic_now_ms() - started).max(0.0);
                let base = remaining_ms.peek().unwrap_or(interval_ms as f64);
                remaining_ms.set(Some((base - elapsed).max(0.0)));
            }
            return;
        }

        let wait_ms = remaining_ms.peek().unwrap_or(interval_ms as f64).max(0.0);
        remaining_ms.set(Some(wait_ms));
        started_at_ms.set(Some(oxidase::time::monotonic_now_ms()));

        let delay_dur = Duration::from_millis(wait_ms.ceil() as u64);
        spawn(async move {
            futures_timer::Delay::new(delay_dur).await;
            if *autoplay_gen.peek() != next_gen {
                return;
            }
            let (_, _, snaps, playing_now, paused_now) = api.peek_snapshot_values();
            if !playing_now || paused_now || api.is_disabled() || snaps <= 1 {
                return;
            }
            remaining_ms.set(None);
            started_at_ms.set(None);
            let _ = api.scroll_next_with_reason(CarouselChangeReason::Timeout);
        });
    });

    use_drop(move || {
        let next_gen = autoplay_gen.peek().wrapping_add(1);
        autoplay_gen.set(next_gen);
        api.stop_drag_guards();
        if let Ok(mut slot) = visibility_guard.try_write()
            && let Some(guard) = slot.take()
        {
            guard.stop();
        }
    });
}

fn build_viewport_base_attrs(api: CarouselApi, custom_id: Option<String>) -> Vec<Attribute> {
    let viewport_attrs = api.viewport_attrs();
    let viewport_id = custom_id.unwrap_or(viewport_attrs.id);
    let disabled = api.is_disabled();

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", viewport_id, None, false));
    base.push(Attribute::new(
        "data-orientation",
        viewport_attrs.data_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-dragging", viewport_attrs.data_dragging);
    push_attr_opt(&mut base, "data-disabled", viewport_attrs.data_disabled);
    if !disabled {
        base.push(Attribute::new("style", "overflow: hidden;", None, false));
    }
    base.push(Attribute::new(
        "onpointerdown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if api.is_disabled() || !api.options().drag {
                    return;
                }
                let ptr_evt: PointerEvent = evt.map(|d| PointerData::from(d));
                if !ptr_evt.default_action_enabled() {
                    return;
                }
                if ptr_evt.pointer_type() == "mouse"
                    && ptr_evt
                        .trigger_button()
                        .is_some_and(|b| b != MouseButton::Primary)
                {
                    return;
                }
                let coords = ptr_evt.client_coordinates();
                api.begin_pointer_drag(coords.x, coords.y);
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerup",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt: PointerEvent = evt.map(|d| PointerData::from(d));
                let coords = ptr_evt.client_coordinates();
                let _ = api.end_pointer_drag(coords.x, coords.y);
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                let _ = api.measure_layout();
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointercancel",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                api.cancel_pointer_drag();
            })
            .erase(),
        ),
        None,
        false,
    ));
    base
}

fn format_track_transform_with_drag(api: CarouselApi, drag_offset_px: f64) -> String {
    if !api.is_dragging() || drag_offset_px == 0.0 || !drag_offset_px.is_finite() {
        return api.track_transform_css();
    }
    if let Some((tx, ty)) = api.track_translate_px() {
        return match api.orientation() {
            CarouselOrientation::Horizontal => {
                format!("translate3d({}px, {ty}px, 0)", tx + drag_offset_px)
            }
            CarouselOrientation::Vertical => {
                format!("translate3d({tx}px, {}px, 0)", ty + drag_offset_px)
            }
        };
    }
    let (x, y) = api.track_translate_percent();
    match api.orientation() {
        CarouselOrientation::Horizontal => {
            format!("translate3d(calc({x}% + {drag_offset_px}px), {y}%, 0)")
        }
        CarouselOrientation::Vertical => {
            format!("translate3d({x}%, calc({y}% + {drag_offset_px}px), 0)")
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub opts: Option<CarouselOptions>,
    #[props(default)]
    pub orientation: Option<CarouselOrientation>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub loop_slides: Option<bool>,
    #[props(default)]
    pub disabled: Option<bool>,
    #[props(default)]
    pub slide_count: Option<usize>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(default)]
    pub set_api: Option<EventHandler<CarouselApi>>,
    #[props(default)]
    pub on_select: Option<EventHandler<usize>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselRoot(props: CarouselRootProps) -> Element {
    let CarouselRootProps {
        id,
        class,
        style,
        opts,
        orientation,
        dir,
        loop_slides,
        disabled,
        slide_count,
        agent,
        set_api,
        on_select,
        on_key_down,
        child,
        attributes,
        children,
    } = props;

    let mut resolved_opts = opts.unwrap_or_default();
    if let Some(o) = orientation {
        resolved_opts.orientation = o;
    }
    let dir_override = dir.or_else(|| opts.map(|o| o.direction));
    resolved_opts.direction = use_direction_context(dir_override);
    if let Some(loop_val) = loop_slides {
        resolved_opts.loop_slides = loop_val;
    }
    if let Some(disabled_val) = disabled {
        resolved_opts.disabled = disabled_val;
    }

    let scope_id = use_stable_id(id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("carousel").child(scope_id);

    let api = use_carousel_runtime(scope, resolved_opts, slide_count, on_select);
    use_context_provider(|| api);

    let mut api_emitted = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        if !*api_emitted.peek() {
            api_emitted.set(true);
            if let Some(handler) = set_api {
                handler.call(api);
            }
        }
    });

    let root_attrs = api.root_attrs();
    let root_id = id.unwrap_or(root_attrs.id);

    use_carousel_autoplay(api, &root_id);

    let active_now = api.active_index();
    let slide_count_now = api.slide_count();
    let snap_count_now = api.snap_count();
    let playing_now = api.is_playing();
    let paused_now = api.is_paused();
    let is_disabled = api.is_disabled();
    let agent_label = root_id.clone();
    use_agent_surface(
        agent.as_ref(),
        SurfaceMetaDefaults::new(),
        || {
            AgentSurface::new("carousel", agent_label)
                .with_disabled(is_disabled)
                .with_snapshot(
                    ComponentSnapshot::new()
                        .with_field("active_index", SnapshotValue::Int(active_now as i64))
                        .with_field("slide_count", SnapshotValue::Int(slide_count_now as i64))
                        .with_field("snap_count", SnapshotValue::Int(snap_count_now as i64))
                        .with_field("playing", SnapshotValue::Bool(playing_now))
                        .with_field("paused", SnapshotValue::Bool(paused_now)),
                )
                .with_actions(vec![
                    ActionDescriptor::new("next", "Advance to the next carousel page", false),
                    ActionDescriptor::new("prev", "Move to the previous carousel page", false),
                    ActionDescriptor::new("scroll_to", "Scroll to a specific page index", true),
                    ActionDescriptor::new("toggle_playing", "Toggle carousel autoplay", false),
                ])
        },
        || {
            Rc::new(move |dispatch| match dispatch.action.as_str() {
                "next" | "scroll_next" => {
                    let tr = api.scroll_next_with_reason(CarouselChangeReason::NextPress);
                    DispatchExecResult::ok()
                        .with_expected("active_index", SnapshotValue::Int(tr.active_index as i64))
                }
                "prev" | "scroll_prev" => {
                    let tr = api.scroll_prev_with_reason(CarouselChangeReason::PreviousPress);
                    DispatchExecResult::ok()
                        .with_expected("active_index", SnapshotValue::Int(tr.active_index as i64))
                }
                "scroll_to" => {
                    let Some(SnapshotValue::Int(idx)) = dispatch.args.get("index") else {
                        return DispatchExecResult::ok()
                            .with_host_error("missing or invalid integer argument 'index'");
                    };
                    if *idx < 0 {
                        return DispatchExecResult::ok()
                            .with_host_error("argument 'index' must be non-negative");
                    }
                    let tr = api.scroll_to_with_reason(
                        *idx as usize,
                        false,
                        CarouselChangeReason::Imperative,
                    );
                    DispatchExecResult::ok()
                        .with_expected("active_index", SnapshotValue::Int(tr.active_index as i64))
                }
                "toggle_playing" => {
                    let _ = api.toggle_playing();
                    let (_, _, _, playing, _) = api.peek_snapshot_values();
                    DispatchExecResult::ok().with_expected("playing", SnapshotValue::Bool(playing))
                }
                other => DispatchExecResult::ok()
                    .with_host_error(format!("unknown carousel action '{other}'")),
            })
        },
        || {
            Rc::new(move || {
                let (active, slides, snaps, playing, paused) = api.peek_snapshot_values();
                ComponentSnapshot::new()
                    .with_field("active_index", SnapshotValue::Int(active as i64))
                    .with_field("slide_count", SnapshotValue::Int(slides as i64))
                    .with_field("snap_count", SnapshotValue::Int(snaps as i64))
                    .with_field("playing", SnapshotValue::Bool(playing))
                    .with_field("paused", SnapshotValue::Bool(paused))
            })
        },
    );

    let mut base = Vec::with_capacity(12);
    base.push(Attribute::new("id", root_id, None, false));
    push_attr_opt(&mut base, "role", root_attrs.role);
    push_attr_opt(
        &mut base,
        "aria-roledescription",
        root_attrs.aria_roledescription,
    );
    base.push(Attribute::new("dir", root_attrs.dir, None, false));
    base.push(Attribute::new(
        "data-orientation",
        root_attrs.data_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-playing", root_attrs.data_playing);
    push_attr_opt(&mut base, "data-paused", root_attrs.data_paused);
    push_attr_opt(&mut base, "data-disabled", root_attrs.data_disabled);
    base.push(Attribute::new(
        "onkeydown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if api.is_disabled() {
                    return;
                }
                let kb_evt: KeyboardEvent = evt.map(|d| KeyboardData::from(d));
                if !kb_evt.default_action_enabled() || is_ime_composing_key(&kb_evt) {
                    return;
                }
                if active_element_keeps_arrows() {
                    return;
                }
                let Some(nav_key) = translate_nav_key(&kb_evt.key()) else {
                    return;
                };
                let modifiers = translate_key_modifiers(kb_evt.modifiers());
                if let Some(intent) = CarouselKeyIntent::from_nav_key(
                    nav_key.into(),
                    modifiers,
                    api.orientation(),
                    api.direction(),
                ) {
                    kb_evt.prevent_default();
                    let _ = api.handle_key_intent(intent);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerenter",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt: PointerEvent = evt.map(|d| PointerData::from(d));
                if ptr_evt.pointer_type() == "mouse" {
                    api.add_pause_cause(CarouselPauseCause::Hover);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerleave",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt: PointerEvent = evt.map(|d| PointerData::from(d));
                if ptr_evt.pointer_type() == "mouse" || ptr_evt.pointer_type().is_empty() {
                    api.remove_pause_cause(CarouselPauseCause::Hover);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onfocusin",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                if api.is_disabled() || is_focus_within_play_toggle(api) {
                    return;
                }
                let _ = api.handle_focus_in();
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<KeyboardData>(&mut user, "onkeydown", on_key_down);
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

#[derive(Clone, PartialEq, Props)]
pub struct CarouselViewportProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselViewport(props: CarouselViewportProps) -> Element {
    let CarouselViewportProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    use_context_provider(|| CarouselViewportPresent);

    let viewport_id = id.unwrap_or_else(|| api.viewport_attrs().id);
    api.set_viewport_id(Some(viewport_id.clone()));
    let mut tracked_vp_id = use_hook(|| CopyValue::new(viewport_id.clone()));
    if tracked_vp_id.try_read().is_ok_and(|cur| *cur != viewport_id) {
        tracked_vp_id.set(viewport_id.clone());
    }

    use_drop(move || {
        if let Ok(prev_id) = tracked_vp_id.try_read() {
            api.clear_viewport_id(&prev_id);
        }
    });

    let base = build_viewport_base_attrs(api, Some(viewport_id));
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

#[derive(Clone, PartialEq, Props)]
pub struct CarouselContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub viewport_class: Option<String>,
    #[props(default, into)]
    pub viewport_style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselContent(props: CarouselContentProps) -> Element {
    let CarouselContentProps {
        id,
        class,
        style,
        viewport_class,
        viewport_style,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let has_outer_viewport = try_consume_context::<CarouselViewportPresent>().is_some();

    let content_attrs = api.content_attrs();
    let content_id = id.unwrap_or(content_attrs.id);
    let disabled = api.is_disabled();
    let vp_id = if has_outer_viewport {
        api.viewport_id()
    } else {
        api.viewport_attrs().id
    };

    api.set_content_id(Some(content_id.clone()));
    if !has_outer_viewport {
        api.set_viewport_id(Some(vp_id.clone()));
    }

    let mut tracked_content_id = use_hook(|| CopyValue::new(content_id.clone()));
    if tracked_content_id
        .try_read()
        .is_ok_and(|cur| *cur != content_id)
    {
        tracked_content_id.set(content_id.clone());
    }
    let mut tracked_implicit_vp_id =
        use_hook(|| CopyValue::new((!has_outer_viewport).then(|| vp_id.clone())));
    let desired_implicit_vp_id = (!has_outer_viewport).then(|| vp_id.clone());
    if tracked_implicit_vp_id
        .try_read()
        .is_ok_and(|cur| *cur != desired_implicit_vp_id)
    {
        tracked_implicit_vp_id.set(desired_implicit_vp_id);
    }

    let mut content_mounted_rev = use_signal(|| 0u64);
    let vp_resize_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    let content_resize_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    let layout_watch_key = CarouselLayoutWatchKey {
        viewport_id: vp_id.clone(),
        content_id: content_id.clone(),
        slide_count: api.slide_count(),
        orientation: api.orientation(),
        direction: api.direction(),
        disabled,
        mounted_rev: content_mounted_rev(),
    };

    use_effect(use_reactive((&layout_watch_key,), {
        let vp_resize_guard = Rc::clone(&vp_resize_guard);
        let content_resize_guard = Rc::clone(&content_resize_guard);
        move |(key,)| {
            if key.disabled || key.slide_count == 0 {
                let prev_vp =
                    std::mem::replace(&mut *vp_resize_guard.borrow_mut(), WatcherGuard::noop());
                prev_vp.stop();
                let prev_ct = std::mem::replace(
                    &mut *content_resize_guard.borrow_mut(),
                    WatcherGuard::noop(),
                );
                prev_ct.stop();
                return;
            }

            let _ = api.measure_layout();

            spawn(async move {
                let _ = oxidase::frame::next_frame().await;
                let _ = api.measure_layout();
            });

            let next_vp_guard =
                start_resize_monitor(&key.viewport_id, ResizeObserverBox::BorderBox, move |_| {
                    let _ = api.measure_layout();
                });
            let prev_vp = std::mem::replace(&mut *vp_resize_guard.borrow_mut(), next_vp_guard);
            prev_vp.stop();

            let next_ct_guard =
                start_resize_monitor(&key.content_id, ResizeObserverBox::BorderBox, move |_| {
                    let _ = api.measure_layout();
                });
            let prev_ct =
                std::mem::replace(&mut *content_resize_guard.borrow_mut(), next_ct_guard);
            prev_ct.stop();
        }
    }));

    use_drop({
        let vp_resize_guard = Rc::clone(&vp_resize_guard);
        let content_resize_guard = Rc::clone(&content_resize_guard);
        move || {
            let prev_vp =
                std::mem::replace(&mut *vp_resize_guard.borrow_mut(), WatcherGuard::noop());
            prev_vp.stop();
            let prev_ct = std::mem::replace(
                &mut *content_resize_guard.borrow_mut(),
                WatcherGuard::noop(),
            );
            prev_ct.stop();
            if let Ok(prev_content) = tracked_content_id.try_read() {
                api.clear_content_id(&prev_content);
            }
            if let Ok(prev_vp_opt) = tracked_implicit_vp_id.try_read()
                && let Some(prev_vp_id) = prev_vp_opt.as_deref()
            {
                api.clear_viewport_id(prev_vp_id);
            }
        }
    });

    let mut track_base = Vec::with_capacity(6);
    track_base.push(Attribute::new("id", content_id, None, false));
    push_attr_opt(&mut track_base, "aria-live", content_attrs.aria_live);
    push_attr_opt(&mut track_base, "aria-atomic", content_attrs.aria_atomic);
    track_base.push(Attribute::new(
        "data-orientation",
        content_attrs.data_orientation,
        None,
        false,
    ));

    if !disabled {
        let drag_offset_px = api.drag_offset_px();
        let transform = format_track_transform_with_drag(api, drag_offset_px);
        let flex_dir = match api.orientation() {
            CarouselOrientation::Horizontal => "row",
            CarouselOrientation::Vertical => "column",
        };
        let transition = if api.is_jump_transition() || api.is_dragging() {
            "none"
        } else {
            "transform 300ms ease"
        };
        let track_style = format!(
            "display: flex; flex-direction: {flex_dir}; transform: {transform}; transition: {transition};"
        );
        track_base.push(Attribute::new("style", track_style, None, false));
    }

    track_base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                if let Ok(mut rev) = content_mounted_rev.try_write() {
                    *rev = rev.wrapping_add(1);
                }
                let _ = api.measure_layout();
            })
            .erase(),
        ),
        None,
        false,
    ));

    let user = collect_user_attrs(class, style, attributes);
    let track_merged = merge_props(track_base, user);

    let track_el = if let Some(child) = child {
        child.call(track_merged)
    } else {
        rsx! {
            div {
                ..track_merged,
                {children}
            }
        }
    };

    if has_outer_viewport {
        return track_el;
    }

    let vp_base = build_viewport_base_attrs(api, Some(vp_id));
    let vp_user = collect_user_attrs(viewport_class, viewport_style, Vec::new());
    let vp_merged = merge_props(vp_base, vp_user);

    rsx! {
        div {
            ..vp_merged,
            {track_el}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselItemProps {
    #[props(default)]
    pub index: Option<usize>,
    #[props(default)]
    pub in_view: Option<bool>,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselItem(props: CarouselItemProps) -> Element {
    let CarouselItemProps {
        index,
        in_view,
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let slide_token = use_hook(|| api.register_slide());
    let mut tracked_index = use_hook(|| CopyValue::new(index.unwrap_or(0)));
    let item_resize_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    let mut item_mounted_rev = use_signal(|| 0u64);

    let slide_index = index.unwrap_or_else(|| api.slide_index_for_token(slide_token).unwrap_or(0));
    tracked_index.set(slide_index);

    let effective_in_view = in_view.unwrap_or_else(|| api.is_slide_in_view(slide_index));
    let item_attrs = api.item_attrs(slide_index, effective_in_view);
    let item_id = id.unwrap_or(item_attrs.id);
    let disabled = api.is_disabled();

    api.register_slide_dom_id(slide_token, slide_index, item_id.clone());

    let item_watch_key = CarouselItemResizeWatchKey {
        item_id: item_id.clone(),
        disabled,
        mounted_rev: item_mounted_rev(),
    };

    use_effect(use_reactive((&item_watch_key,), {
        let item_resize_guard = Rc::clone(&item_resize_guard);
        move |(key,)| {
            if key.disabled {
                let prev = std::mem::replace(
                    &mut *item_resize_guard.borrow_mut(),
                    WatcherGuard::noop(),
                );
                prev.stop();
                return;
            }
            let next_guard =
                start_resize_monitor(&key.item_id, ResizeObserverBox::BorderBox, move |_| {
                    let _ = api.measure_layout();
                });
            let prev = std::mem::replace(&mut *item_resize_guard.borrow_mut(), next_guard);
            prev.stop();
        }
    }));

    use_drop({
        let item_resize_guard = Rc::clone(&item_resize_guard);
        move || {
            let prev =
                std::mem::replace(&mut *item_resize_guard.borrow_mut(), WatcherGuard::noop());
            prev.stop();
            api.clear_focused_slide(*tracked_index.peek());
            api.unregister_slide(slide_token);
        }
    });

    let mut base = Vec::with_capacity(13);
    base.push(Attribute::new("id", item_id, None, false));
    push_attr_opt(&mut base, "role", item_attrs.role);
    push_attr_opt(
        &mut base,
        "aria-roledescription",
        item_attrs.aria_roledescription,
    );
    push_attr_opt(&mut base, "aria-label", item_attrs.aria_label);
    push_attr_opt(&mut base, "aria-hidden", item_attrs.aria_hidden);
    if item_attrs.inert {
        base.push(Attribute::new("inert", true, None, false));
    }
    base.push(Attribute::new(
        "data-orientation",
        item_attrs.data_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-active", item_attrs.data_active);
    push_attr_opt(&mut base, "data-in-view", item_attrs.data_in_view);
    base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                if let Ok(mut rev) = item_mounted_rev.try_write() {
                    *rev = rev.wrapping_add(1);
                }
                let _ = api.measure_layout();
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onfocusin",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                api.set_focused_slide(Some(slide_index));
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onfocusout",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                api.clear_focused_slide(slide_index);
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

#[derive(Clone, PartialEq, Props)]
pub struct CarouselPreviousProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselPrevious(props: CarouselPreviousProps) -> Element {
    let CarouselPreviousProps {
        id,
        class,
        style,
        disabled,
        on_click,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let step_attrs = api.previous_attrs();
    let effective_disabled = step_attrs.is_disabled() || disabled;
    let step_id = id.unwrap_or(step_attrs.id);

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", step_id, None, false));
    base.push(Attribute::new("type", step_attrs.button_type, None, false));
    base.push(Attribute::new(
        "aria-controls",
        step_attrs.aria_controls,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-label",
        step_attrs.aria_label,
        None,
        false,
    ));
    if effective_disabled {
        base.push(Attribute::new("aria-disabled", "true", None, false));
        base.push(Attribute::new("data-disabled", "", None, false));
    }
    if step_attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if disabled || !api.can_scroll_prev() {
                    return;
                }
                let mouse_evt: MouseEvent = evt.map(|d| MouseData::from(d));
                if !mouse_evt.default_action_enabled() {
                    return;
                }
                api.scroll_prev();
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    if !effective_disabled {
        push_event_handler::<MouseData>(&mut user, "onclick", on_click);
    }
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselNextProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselNext(props: CarouselNextProps) -> Element {
    let CarouselNextProps {
        id,
        class,
        style,
        disabled,
        on_click,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let step_attrs = api.next_attrs();
    let effective_disabled = step_attrs.is_disabled() || disabled;
    let step_id = id.unwrap_or(step_attrs.id);

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", step_id, None, false));
    base.push(Attribute::new("type", step_attrs.button_type, None, false));
    base.push(Attribute::new(
        "aria-controls",
        step_attrs.aria_controls,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-label",
        step_attrs.aria_label,
        None,
        false,
    ));
    if effective_disabled {
        base.push(Attribute::new("aria-disabled", "true", None, false));
        base.push(Attribute::new("data-disabled", "", None, false));
    }
    if step_attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if disabled || !api.can_scroll_next() {
                    return;
                }
                let mouse_evt: MouseEvent = evt.map(|d| MouseData::from(d));
                if !mouse_evt.default_action_enabled() {
                    return;
                }
                api.scroll_next();
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    if !effective_disabled {
        push_event_handler::<MouseData>(&mut user, "onclick", on_click);
    }
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselPlayToggleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselPlayToggle(props: CarouselPlayToggleProps) -> Element {
    let CarouselPlayToggleProps {
        id,
        class,
        style,
        on_click,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let toggle_attrs = api.play_toggle_attrs();
    let toggle_id = id.unwrap_or(toggle_attrs.id);
    api.set_play_toggle_id(Some(toggle_id.clone()));

    use_drop(move || {
        api.set_play_toggle_id(None);
    });

    let mut base = Vec::with_capacity(7);
    base.push(Attribute::new("id", toggle_id, None, false));
    base.push(Attribute::new("type", toggle_attrs.button_type, None, false));
    base.push(Attribute::new(
        "aria-controls",
        toggle_attrs.aria_controls,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-playing", toggle_attrs.data_playing);
    push_attr_opt(&mut base, "data-paused", toggle_attrs.data_paused);
    if toggle_attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if api.is_disabled() {
                    return;
                }
                let mouse_evt: MouseEvent = evt.map(|d| MouseData::from(d));
                if !mouse_evt.default_action_enabled() {
                    return;
                }
                let _ = api.toggle_playing();
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    if !api.is_disabled() {
        push_event_handler::<MouseData>(&mut user, "onclick", on_click);
    }
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselIndicatorGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselIndicatorGroup(props: CarouselIndicatorGroupProps) -> Element {
    let CarouselIndicatorGroupProps {
        id,
        class,
        style,
        on_key_down,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let group_attrs = api.indicator_group_attrs();
    let group_id = id.unwrap_or(group_attrs.id);

    let mut base = Vec::with_capacity(6);
    base.push(Attribute::new("id", group_id, None, false));
    base.push(Attribute::new("role", group_attrs.role, None, false));
    base.push(Attribute::new(
        "aria-label",
        group_attrs.aria_label,
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        group_attrs.data_orientation,
        None,
        false,
    ));
    if group_attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "onkeydown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if api.is_disabled() {
                    return;
                }
                let kb_evt: KeyboardEvent = evt.map(|d| KeyboardData::from(d));
                if !kb_evt.default_action_enabled() || is_ime_composing_key(&kb_evt) {
                    return;
                }
                let Some(nav_key) = translate_nav_key(&kb_evt.key()) else {
                    return;
                };
                let modifiers = translate_key_modifiers(kb_evt.modifiers());
                if let Some(intent) = CarouselKeyIntent::from_indicator_nav_key(
                    nav_key.into(),
                    modifiers,
                    api.direction(),
                ) {
                    kb_evt.prevent_default();
                    kb_evt.stop_propagation();
                    let transition = api.handle_indicator_key_intent(intent);
                    api.focus_indicator(transition.active_index);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<KeyboardData>(&mut user, "onkeydown", on_key_down);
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

#[derive(Clone, PartialEq, Props)]
pub struct CarouselIndicatorProps {
    pub index: usize,
    #[props(default = false)]
    pub jump: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselIndicator(props: CarouselIndicatorProps) -> Element {
    let CarouselIndicatorProps {
        index,
        jump,
        id,
        class,
        style,
        on_click,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let indicator_attrs = api.indicator_attrs(index);
    let indicator_id = id.unwrap_or(indicator_attrs.id);
    api.register_indicator_id(index, indicator_id.clone());

    use_drop(move || {
        api.unregister_indicator_mount(index);
        api.unregister_indicator_id(index);
    });

    let mut base = Vec::with_capacity(11);
    base.push(Attribute::new("id", indicator_id, None, false));
    base.push(Attribute::new("role", indicator_attrs.role, None, false));
    base.push(Attribute::new(
        "type",
        indicator_attrs.button_type,
        None,
        false,
    ));
    base.push(Attribute::new(
        "tabindex",
        indicator_attrs.tabindex.to_string(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-selected",
        indicator_attrs.aria_selected,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-controls",
        indicator_attrs.aria_controls,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-label",
        indicator_attrs.aria_label,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-selected", indicator_attrs.data_selected);
    if indicator_attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let mounted_evt: MountedEvent = evt.map(|d| MountedData::from(d));
                api.register_indicator_mount(index, mounted_evt.data());
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if api.is_disabled() {
                    return;
                }
                let mouse_evt: MouseEvent = evt.map(|d| MouseData::from(d));
                if !mouse_evt.default_action_enabled() {
                    return;
                }
                let _ = api.scroll_to_with_reason(index, jump, CarouselChangeReason::ItemPress);
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<MouseData>(&mut user, "onclick", on_click);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}
