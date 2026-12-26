use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::kernel::KeyModifiers;
use ui_sdk::resizable::{
    PanelSizes, ResizableDirection, ResizableKeyIntent, ResizableOrientation, ResizableSize,
};

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, use_agent_surface,
};
use crate::compat::resizable::{
    push_resizable_group_compat_attrs, push_resizable_handle_compat_attrs,
    push_resizable_panel_compat_attrs,
};
use monoxus_dom_foundation::foundation::{
    browser::{
        ResizeObserverBox, get_element_client_rect,
        pointer::{try_release_pointer_capture, try_set_pointer_capture},
        use_element_size_with_mount,
    },
    compose::{
        MergePropsConfig, collect_user_attrs, merge_props, merge_props_with_config, push_attr_opt,
        push_event_handler,
    },
    keyboard::{is_ime_composing_key, translate_nav_key},
    shared::{ScopeHandle, use_direction_context, use_stable_id},
};

use super::runtime::{
    DEFAULT_RESIZABLE_REM_SIZE_PX, OptionalResizableSize, ResizableGroupContext,
    ResizableStorageHandle, start_dom_drag_with_capture, use_resizable_group_context,
    use_resizable_group_runtime,
};
#[cfg(target_arch = "wasm32")]
use super::runtime::hydrate_layout_wasm_local_storage;
#[cfg(target_arch = "wasm32")]
use ui_sdk::resizable::resizable_storage_key;

#[derive(Clone, PartialEq, Props)]
pub struct ResizablePanelGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub orientation: ResizableOrientation,
    #[props(default)]
    pub direction: Option<ResizableDirection>,
    #[props(default)]
    pub layout: Option<Vec<f64>>,
    #[props(default)]
    pub default_layout: Option<Vec<f64>>,
    #[props(default, into)]
    pub auto_save_id: Option<String>,
    #[props(default)]
    pub storage: Option<ResizableStorageHandle>,
    #[props(default)]
    pub on_layout_change: Option<EventHandler<Vec<f64>>>,
    #[props(default)]
    pub on_layout_commit: Option<EventHandler<Vec<f64>>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = 1.0)]
    pub step: f64,
    #[props(default = 10.0)]
    pub large_step: f64,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

fn build_resizable_snapshot(ctx: ResizableGroupContext) -> ComponentSnapshot {
    let (layout, orientation, panel_ids) = ctx
        .state
        .try_peek()
        .map(|s| {
            (
                s.layout().to_vec(),
                s.orientation().as_str().to_owned(),
                s.panel_ids().to_vec(),
            )
        })
        .unwrap_or_else(|_| (Vec::new(), String::from("horizontal"), Vec::new()));

    ComponentSnapshot::new()
        .with_field(
            "layout",
            SnapshotValue::List(layout.into_iter().map(SnapshotValue::Float).collect()),
        )
        .with_field("orientation", SnapshotValue::Text(orientation))
        .with_field(
            "panel_ids",
            SnapshotValue::List(panel_ids.into_iter().map(SnapshotValue::Text).collect()),
        )
}

#[component]
pub fn ResizablePanelGroup(props: ResizablePanelGroupProps) -> Element {
    let ResizablePanelGroupProps {
        id,
        orientation,
        direction,
        layout,
        default_layout,
        auto_save_id,
        storage,
        on_layout_change,
        on_layout_commit,
        agent,
        disabled,
        step,
        large_step,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let resolved_direction = use_direction_context(direction);
    let stable_id = use_stable_id(id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("resizable").child(stable_id.clone());
    let group_id = id.unwrap_or_else(|| scope.token());

    let ctx = use_resizable_group_runtime(
        scope,
        group_id.clone(),
        orientation,
        resolved_direction,
        disabled,
        step,
        large_step,
        layout,
        default_layout,
        auto_save_id.clone(),
        storage,
        on_layout_change,
        on_layout_commit,
    );
    use_context_provider(|| ctx);

    let mut mounted_rev = use_signal(|| 0u64);
    let group_size_sig =
        use_element_size_with_mount(&group_id, ResizeObserverBox::BorderBox, mounted_rev);

    use_effect({
        let group_id = group_id.clone();
        move || {
            let current_orientation = ctx.orientation();
            let observed = *group_size_sig.read();
            let panel_sum = ctx.measure_panel_sum_px();
            let fallback_group = observed
                .map(|sz| match current_orientation {
                    ResizableOrientation::Horizontal => sz.width,
                    ResizableOrientation::Vertical => sz.height,
                })
                .filter(|v| v.is_finite() && *v > 0.0)
                .or_else(|| {
                    get_element_client_rect(&group_id).and_then(|rect| {
                        let v = match current_orientation {
                            ResizableOrientation::Horizontal => rect.width,
                            ResizableOrientation::Vertical => rect.height,
                        };
                        (v.is_finite() && v > 0.0).then_some(v)
                    })
                });
            if let Some(space) = panel_sum.or(fallback_group) {
                ctx.set_container_size_px(space);
            }
        }
    });

    #[cfg(target_arch = "wasm32")]
    use_effect(use_reactive((&auto_save_id,), move |(save_id,)| {
        let _ = mounted_rev();
        if let Some(id_val) = save_id
            && !ctx.has_custom_storage()
        {
            hydrate_layout_wasm_local_storage(ctx, resizable_storage_key(&id_val));
        }
    }));

    let agent_label = group_id.clone();
    use_agent_surface(
        agent.as_ref(),
        SurfaceMetaDefaults::new(),
        || {
            AgentSurface::new("resizable", agent_label)
                .with_disabled(disabled)
                .with_snapshot(build_resizable_snapshot(ctx))
                .with_actions(vec![
                    ActionDescriptor::new(
                        "resize",
                        "Resize panel group to a target percentage layout or resize a single panel",
                        true,
                    ),
                    ActionDescriptor::new("collapse", "Collapse a collapsible panel by id", true),
                    ActionDescriptor::new("expand", "Expand a collapsed panel by id", true),
                ])
        },
        || {
            Rc::new(move |dispatch| match dispatch.action.as_str() {
                "resize" => {
                    if let Some(SnapshotValue::List(items)) = dispatch.args.get("layout") {
                        let mut next = Vec::with_capacity(items.len());
                        for item in items {
                            match item {
                                SnapshotValue::Float(v) if v.is_finite() => next.push(*v),
                                SnapshotValue::Int(n) => next.push(*n as f64),
                                _ => {
                                    return DispatchExecResult::ok().with_host_error(
                                        "all elements of 'layout' must be finite numbers",
                                    );
                                }
                            }
                        }
                        let _ = ctx.apply_imperative_layout(&next);
                        DispatchExecResult::ok()
                    } else if let Some(SnapshotValue::Text(panel_id)) =
                        dispatch.args.get("panel_id")
                    {
                        let size = match dispatch.args.get("size") {
                            Some(SnapshotValue::Float(v)) if v.is_finite() => {
                                ResizableSize::Percent(*v)
                            }
                            Some(SnapshotValue::Int(n)) => ResizableSize::Percent(*n as f64),
                            Some(SnapshotValue::Text(raw)) => match ResizableSize::parse(raw) {
                                Some(parsed) => parsed,
                                None => {
                                    return DispatchExecResult::ok()
                                        .with_host_error("invalid 'size' string");
                                }
                            },
                            _ => {
                                return DispatchExecResult::ok()
                                    .with_host_error("missing or invalid 'size' argument");
                            }
                        };
                        let _ = ctx.resize_panel_by_id(panel_id, size);
                        DispatchExecResult::ok()
                    } else {
                        DispatchExecResult::ok()
                            .with_host_error("expected 'layout' list or 'panel_id' + 'size'")
                    }
                }
                "collapse" => {
                    let Some(SnapshotValue::Text(panel_id)) = dispatch.args.get("panel_id") else {
                        return DispatchExecResult::ok()
                            .with_host_error("missing string argument 'panel_id'");
                    };
                    let _ = ctx.collapse_panel_by_id(panel_id);
                    DispatchExecResult::ok()
                }
                "expand" => {
                    let Some(SnapshotValue::Text(panel_id)) = dispatch.args.get("panel_id") else {
                        return DispatchExecResult::ok()
                            .with_host_error("missing string argument 'panel_id'");
                    };
                    let _ = ctx.expand_panel_by_id(panel_id);
                    DispatchExecResult::ok()
                }
                other => DispatchExecResult::ok()
                    .with_host_error(format!("unknown resizable action '{other}'")),
            })
        },
        || Rc::new(move || build_resizable_snapshot(ctx)),
    );

    let group_attrs = ctx.group_attrs();
    let flex_dir = match orientation {
        ResizableOrientation::Horizontal => "row",
        ResizableOrientation::Vertical => "column",
    };
    let base_style = format!("display: flex; flex-direction: {flex_dir}; overflow: hidden;");

    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new("id", group_id, None, false));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new(
        "dir",
        resolved_direction.as_str(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-orientation",
        group_attrs.aria_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        group_attrs.data_orientation(),
        None,
        false,
    ));
    push_resizable_group_compat_attrs(&mut base, orientation);
    push_attr_opt(&mut base, "data-disabled", group_attrs.data_disabled());
    push_attr_opt(&mut base, "data-dragging", group_attrs.data_dragging());

    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |_evt: MountedEvent| {
            mounted_rev += 1;
        })),
    );

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &["onmounted"],
        },
    );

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
pub struct ResizablePanelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub order: Option<usize>,
    #[props(default, into)]
    pub default_size: OptionalResizableSize,
    #[props(default = ResizableSize::Percent(0.0), into)]
    pub min_size: ResizableSize,
    #[props(default = ResizableSize::Percent(100.0), into)]
    pub max_size: ResizableSize,
    #[props(default = false)]
    pub collapsible: bool,
    #[props(default = ResizableSize::Percent(0.0), into)]
    pub collapsed_size: ResizableSize,
    #[props(default)]
    pub on_collapse: Option<EventHandler<()>>,
    #[props(default)]
    pub on_expand: Option<EventHandler<()>>,
    #[props(default)]
    pub on_resize: Option<EventHandler<f64>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn ResizablePanel(props: ResizablePanelProps) -> Element {
    let ResizablePanelProps {
        id,
        order,
        default_size,
        min_size,
        max_size,
        collapsible,
        collapsed_size,
        on_collapse,
        on_expand,
        on_resize,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_resizable_group_context();
    let mount_seq = use_hook(|| ctx.allocate_mount_seq());
    let stable_id = use_stable_id(id.clone().map(Cow::Owned));
    let panel_id = id.unwrap_or_else(|| format!("{stable_id}-panel"));

    let mut panel_sizes = PanelSizes::new()
        .with_min_size(min_size)
        .with_max_size(max_size)
        .with_collapsible(collapsible)
        .with_collapsed_size(collapsed_size);
    if let Some(initial) = default_size.into_option() {
        panel_sizes = panel_sizes.with_default_size(initial);
    }

    ctx.register_panel(
        panel_id.clone(),
        order,
        mount_seq,
        panel_sizes,
        on_collapse,
        on_expand,
        on_resize,
    );

    let panel_id_for_drop = panel_id.clone();
    use_drop(move || {
        ctx.unregister_panel(&panel_id_for_drop);
    });

    let panel_attrs = ctx.panel_attrs(&panel_id);
    let size = ctx
        .panel_size(&panel_id)
        .or_else(|| {
            default_size.into_option().and_then(|s| {
                s.to_percent(ctx.container_size_px(), DEFAULT_RESIZABLE_REM_SIZE_PX)
            })
        })
        .unwrap_or(0.0);
    let orientation_str = panel_attrs
        .as_ref()
        .map(|a| a.data_orientation())
        .unwrap_or_else(|| ctx.orientation().as_str());
    let collapsed = panel_attrs.as_ref().and_then(|a| a.data_collapsed());
    let inert = panel_attrs.as_ref().is_some_and(|a| a.inert());

    let base_style = format!("flex: 0 1 {size}%; min-width: 0; min-height: 0;");

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", panel_id, None, false));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new(
        "data-orientation",
        orientation_str,
        None,
        false,
    ));
    push_resizable_panel_compat_attrs(&mut base, size);
    push_attr_opt(&mut base, "data-collapsed", collapsed);
    if inert {
        base.push(Attribute::new("inert", true, None, false));
    }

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
pub struct ResizableHandleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub order: Option<usize>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_dragging: Option<EventHandler<bool>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn ResizableHandle(props: ResizableHandleProps) -> Element {
    let ResizableHandleProps {
        id,
        order,
        disabled,
        on_dragging,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_resizable_group_context();
    let mount_seq = use_hook(|| ctx.allocate_mount_seq());
    let stable_id = use_stable_id(id.clone().map(Cow::Owned));
    let handle_id = id.unwrap_or_else(|| format!("{stable_id}-handle"));

    ctx.register_handle(handle_id.clone(), order, mount_seq, disabled, on_dragging);

    let handle_id_for_drop = handle_id.clone();
    use_drop(move || {
        ctx.unregister_handle(&handle_id_for_drop);
    });

    let mounted_el = use_hook(|| Rc::new(RefCell::new(None::<oxidase::Element>)));

    let handle_attrs = ctx.handle_attrs(&handle_id);
    let interaction_state = ctx.handle_interaction_state(&handle_id);
    let orientation = ctx.orientation();
    let effective_disabled = disabled || ctx.is_disabled();

    let mut base = Vec::with_capacity(26);
    base.push(Attribute::new("id", handle_id.clone(), None, false));
    base.push(Attribute::new(
        "style",
        "flex: none; touch-action: none; user-select: none;",
        None,
        false,
    ));
    base.push(Attribute::new(
        "role",
        handle_attrs.as_ref().map(|a| a.role()).unwrap_or("separator"),
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-orientation",
        handle_attrs
            .as_ref()
            .map(|a| a.aria_orientation())
            .unwrap_or_else(|| orientation.separator_aria_orientation()),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        handle_attrs
            .as_ref()
            .map(|a| a.data_orientation())
            .unwrap_or_else(|| orientation.as_str()),
        None,
        false,
    ));
    if let Some(ref attrs) = handle_attrs {
        if let Some(ti) = attrs.tabindex() {
            base.push(Attribute::new("tabindex", ti.to_string(), None, false));
        }
        base.push(Attribute::new(
            "aria-valuenow",
            attrs.aria_valuenow().to_string(),
            None,
            false,
        ));
        base.push(Attribute::new(
            "aria-valuemin",
            attrs.aria_valuemin().to_string(),
            None,
            false,
        ));
        base.push(Attribute::new(
            "aria-valuemax",
            attrs.aria_valuemax().to_string(),
            None,
            false,
        ));
        base.push(Attribute::new(
            "aria-controls",
            attrs.aria_controls().to_string(),
            None,
            false,
        ));
        push_attr_opt(&mut base, "aria-disabled", attrs.aria_disabled());
        push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
        push_resizable_handle_compat_attrs(&mut base, interaction_state);
        push_attr_opt(&mut base, "data-dragging", attrs.data_dragging());
        push_attr_opt(&mut base, "data-hovering", attrs.data_hovering());
    } else {
        if effective_disabled {
            base.push(Attribute::new("aria-disabled", "true", None, false));
            base.push(Attribute::new("data-disabled", "", None, false));
        }
        push_resizable_handle_compat_attrs(&mut base, interaction_state);
    }

    {
        let mounted_el = Rc::clone(&mounted_el);
        push_event_handler(
            &mut base,
            "onmounted",
            Some(EventHandler::new(move |evt: MountedEvent| {
                *mounted_el.borrow_mut() = Some(oxidase::Element::from_mounted(evt.data()));
            })),
        );
    }
    {
        let hid = handle_id.clone();
        let mounted_el = Rc::clone(&mounted_el);
        push_event_handler(
            &mut base,
            "onpointerdown",
            Some(EventHandler::new(move |evt: PointerEvent| {
                if effective_disabled {
                    return;
                }
                if evt
                    .trigger_button()
                    .is_some_and(|b| b != dioxus::html::input_data::MouseButton::Primary)
                {
                    return;
                }
                evt.prevent_default();
                let coords = evt.data().client_coordinates();
                let extracted_pid = oxidase::dom::extract_pointer_id(&evt.data());
                let handle_el = mounted_el.borrow().clone().or_else(|| {
                    oxidase::dom::Document::current().and_then(|doc| doc.element_by_id(&hid))
                });
                let captured_pid = try_set_pointer_capture(&evt.data(), handle_el.as_ref());
                let pid = captured_pid.or(Some(extracted_pid));
                let is_touch = evt.pointer_type() == "touch";
                if !start_dom_drag_with_capture(
                    ctx,
                    &hid,
                    coords.x,
                    coords.y,
                    pid,
                    is_touch,
                    handle_el.clone(),
                    captured_pid,
                ) && captured_pid.is_some()
                {
                    try_release_pointer_capture(Some(&evt), handle_el.as_ref(), captured_pid);
                }
            })),
        );
    }
    push_event_handler(
        &mut base,
        "onpointerup",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !ctx.is_dragging() {
                return;
            }
            let pid = Some(oxidase::dom::extract_pointer_id(&evt.data()));
            ctx.end_drag(pid);
        })),
    );
    push_event_handler(
        &mut base,
        "onpointercancel",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !ctx.is_dragging() {
                return;
            }
            let pid = Some(oxidase::dom::extract_pointer_id(&evt.data()));
            ctx.end_drag(pid);
        })),
    );
    push_event_handler(
        &mut base,
        "onlostpointercapture",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !ctx.is_dragging() {
                return;
            }
            let pid = Some(oxidase::dom::extract_pointer_id(&evt.data()));
            ctx.end_drag(pid);
        })),
    );
    {
        let hid = handle_id.clone();
        push_event_handler(
            &mut base,
            "onpointerenter",
            Some(EventHandler::new(move |_evt: PointerEvent| {
                ctx.set_hovering_handle(&hid, true);
            })),
        );
    }
    {
        let hid = handle_id.clone();
        push_event_handler(
            &mut base,
            "onpointerleave",
            Some(EventHandler::new(move |_evt: PointerEvent| {
                ctx.set_hovering_handle(&hid, false);
            })),
        );
    }
    {
        let hid = handle_id.clone();
        push_event_handler(
            &mut base,
            "ondoubleclick",
            Some(EventHandler::new(move |evt: MouseEvent| {
                if effective_disabled {
                    return;
                }
                if ctx.toggle_handle(&hid) {
                    evt.prevent_default();
                }
            })),
        );
    }
    {
        let hid = handle_id;
        push_event_handler(
            &mut base,
            "onkeydown",
            Some(EventHandler::new(move |evt: KeyboardEvent| {
                if is_ime_composing_key(&evt) {
                    return;
                }
                let Some(nav_key) = translate_nav_key(&evt.key()) else {
                    return;
                };
                let raw_mods = evt.modifiers();
                let mods = KeyModifiers {
                    shift: raw_mods.contains(Modifiers::SHIFT),
                    ctrl: raw_mods.contains(Modifiers::CONTROL),
                    alt: raw_mods.contains(Modifiers::ALT),
                    meta: raw_mods.contains(Modifiers::META),
                };
                let Some(intent) = ResizableKeyIntent::from_nav_key(nav_key.into(), mods) else {
                    return;
                };
                if ctx.handle_keydown(&hid, intent, mods.shift) {
                    evt.prevent_default();
                }
            })),
        );
    }

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &[
                "onmounted",
                "onpointerup",
                "onpointercancel",
                "onlostpointercapture",
            ],
        },
    );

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
