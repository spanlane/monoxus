use std::rc::Rc;

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{
        FloatingContentChildProps, collect_user_attrs, join_styles, merge_props, push_attr_opt,
        push_event_handler,
    },
    overlay::{
        DismissBehavior, FloatingPlacement, FloatingReadiness, OverlayBranchContext,
        PlacementAlign, PlacementSide, StickyStrategy, serialize_css_custom_properties,
        use_overlay_branch_provider, use_register_parent_overlay_branches,
    },
    shared::Direction,
    state::sync_signal,
};
use crate::menu::{
    MenuContentAttributes, MenuOutsideEvent, MenuPart, MenuPreventableEvent, MenuRootContext,
    MenuSurfaceContext, MenuSurfaceRuntime, MenuVariant,
};

/// Build floating wrapper style with canonical `--monoxus-*` and `--radix-*` geometry CSS custom properties.
pub fn build_menu_wrapper_style(
    root: &MenuRootContext,
    placement: Option<&FloatingPlacement>,
    readiness: FloatingReadiness,
    z_index: Option<&str>,
) -> String {
    let base_style = match placement {
        Some(pl) => pl.wrapper_style(readiness, z_index),
        None => FloatingReadiness::wrapper_measuring_style(z_index),
    };
    let vars_buf = placement
        .map(|pl| serialize_css_custom_properties(&root.css_vars(pl)))
        .unwrap_or_default();
    format!("{base_style}{vars_buf}")
}

/// Child composition callback variant for floating vs static menu surfaces.
pub(crate) enum MenuSurfaceChild {
    Floating(Option<Callback<FloatingContentChildProps, Element>>),
    Static(Option<Callback<Vec<Attribute>, Element>>),
}

/// Plain Rust specification for [`render_menu_surface`] shared by `MenuContent`, `MenuContentStatic`,
/// `MenuSubContent`, and `MenuSubContentStatic` (zero internal `#[component]`, `Dioxus #5894`).
pub(crate) struct MenuSurfaceViewSpec {
    pub root: MenuRootContext,
    pub surface: MenuSurfaceRuntime,
    pub parent_surface: Option<MenuSurfaceRuntime>,
    pub close_this_submenu: Option<Rc<dyn Fn(bool)>>,
    pub is_floating: bool,
    pub is_open: bool,
    pub part: MenuPart,
    pub labelledby: Option<String>,
    pub default_static_side: PlacementSide,
    pub hide_when_detached: bool,
    pub class: Option<String>,
    pub style: Option<String>,
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    pub on_pointer_enter: Option<EventHandler<PointerEvent>>,
    pub on_pointer_move: Option<EventHandler<PointerEvent>>,
    pub on_pointer_leave: Option<EventHandler<PointerEvent>>,
    pub child: MenuSurfaceChild,
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Plain Rust render helper unifying `MenuContent`, `MenuContentStatic`, `MenuSubContent`, and
/// `MenuSubContentStatic` (`Dioxus #5894`, `Dioxus #3717`).
pub(crate) fn render_menu_surface(spec: MenuSurfaceViewSpec) -> Element {
    let mut static_sig = spec.surface.is_static_surface;
    sync_signal(&mut static_sig, !spec.is_floating);

    let parent_branch = try_consume_context::<OverlayBranchContext>();
    let should_render = spec.surface.should_render_content();
    let content_id = spec.surface.current_content_id();
    let wrapper_id = spec.surface.current_wrapper_id();
    let portal_id = spec
        .surface
        .portal_id
        .read()
        .clone()
        .unwrap_or_else(|| format!("{}-portal", spec.surface.surface_key));

    let branch_ids = if spec.is_floating {
        vec![content_id.clone(), wrapper_id.clone(), portal_id]
    } else {
        vec![content_id.clone(), portal_id]
    };
    use_register_parent_overlay_branches(parent_branch, spec.is_open, branch_ids);

    {
        let surf_reg = spec.surface.clone();
        let surf_unreg = spec.surface.clone();
        use_overlay_branch_provider(
            move |branch: String| surf_reg.register_branch(branch),
            move |branch: String| surf_unreg.unregister_branch(&branch),
        );
    }

    let ctx_surface = spec.surface.clone();
    let ctx_parent = spec.parent_surface;
    let ctx_close_sub = spec.close_this_submenu;
    use_context_provider(move || MenuSurfaceContext {
        surface: ctx_surface,
        parent_surface: ctx_parent,
        close_this_submenu: ctx_close_sub,
    });

    if !should_render {
        return rsx! {};
    }

    let placement = spec.is_floating.then(|| spec.surface.placement()).flatten();
    let readiness = if spec.is_floating {
        spec.surface.readiness()
    } else {
        FloatingReadiness::Ready
    };
    let is_measuring = spec.is_floating && readiness == FloatingReadiness::Measuring;
    let hidden_detached = spec.is_floating
        && spec.hide_when_detached
        && placement
            .as_ref()
            .is_some_and(FloatingPlacement::reference_hidden);

    let data_side = if spec.is_floating {
        placement
            .as_ref()
            .map(|p| p.side().as_str())
            .unwrap_or_else(|| spec.surface.side.read().as_str())
    } else {
        spec.default_static_side.as_str()
    };
    let data_align = if spec.is_floating {
        placement
            .as_ref()
            .map(|p| p.align().as_str())
            .unwrap_or_else(|| spec.surface.align.read().as_str())
    } else {
        PlacementAlign::Start.as_str()
    };

    let attrs = MenuContentAttributes::new(
        content_id,
        wrapper_id.clone(),
        spec.labelledby,
        spec.root.direction(),
        spec.is_open,
        data_side,
        data_align,
        spec.root.variant,
        spec.part,
    );

    let data_starting_style = spec.surface.data_starting_style();
    let data_ending_style = spec.surface.data_ending_style();
    let is_presence_hidden = spec.surface.is_presence_hidden();

    let has_pointer_events = spec
        .style
        .as_deref()
        .is_some_and(|s| s.contains("pointer-events:"));
    let base_content_style = if spec.is_floating {
        let vars_inline = if is_measuring {
            String::new()
        } else {
            placement
                .as_ref()
                .map(|pl| serialize_css_custom_properties(&spec.root.css_vars(pl)))
                .unwrap_or_default()
        };
        let visibility_part = if hidden_detached || is_measuring {
            "visibility: hidden;"
        } else {
            "visibility: visible;"
        };
        let pointer_events_part = if !is_measuring && spec.is_open {
            "pointer-events: auto; outline: none;"
        } else {
            "pointer-events: none; outline: none;"
        };
        let mut style_parts: Vec<&str> = Vec::with_capacity(4);
        style_parts.push(vars_inline.as_str());
        style_parts.push(pointer_events_part);
        style_parts.push(visibility_part);
        #[cfg(not(target_arch = "wasm32"))]
        if is_measuring {
            style_parts.push("animation-name: none;");
        }
        join_styles(style_parts)
    } else {
        let pointer_events_part = if !spec.is_open {
            "pointer-events: none;"
        } else if !has_pointer_events {
            "pointer-events: auto;"
        } else {
            ""
        };
        join_styles([pointer_events_part])
    };

    let kd_surface = spec.surface.clone();
    let kd_root = spec.root.clone();
    let on_key_down_base = EventHandler::new(move |evt: KeyboardEvent| {
        kd_surface.handle_keydown(&evt, &kd_root);
    });

    let part_attr = spec.part.static_data_attr_name(spec.root.variant);
    let data_state_str = attrs.data_state.as_str();

    let mut base = Vec::with_capacity(21);
    base.push(Attribute::new("id", attrs.id, None, false));
    push_attr_opt(&mut base, "style", base_content_style);
    #[cfg(target_arch = "wasm32")]
    if is_measuring {
        base.push(Attribute::new("animation-name", "none", Some("style"), false));
    }
    if is_presence_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("role", attrs.role, None, false));
    base.push(Attribute::new("tabindex", attrs.tabindex, None, false));
    base.push(Attribute::new("dir", attrs.dir, None, false));
    base.push(Attribute::new(
        "aria-orientation",
        attrs.aria_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-labelledby", attrs.aria_labelledby);
    base.push(Attribute::new("data-state", data_state_str, None, false));
    base.push(Attribute::new("data-side", attrs.data_side, None, false));
    base.push(Attribute::new("data-align", attrs.data_align, None, false));
    push_attr_opt(&mut base, "data-starting-style", data_starting_style);
    push_attr_opt(&mut base, "data-ending-style", data_ending_style);
    base.push(Attribute::new(part_attr, "", None, false));

    if spec.is_floating {
        let mount_surface = spec.surface.clone();
        push_event_handler::<MountedData>(
            &mut base,
            "onmounted",
            Some(EventHandler::new(move |evt: MountedEvent| {
                mount_surface.capture_content_mount(evt.data());
            })),
        );
        push_event_handler::<PointerData>(&mut base, "onpointerenter", spec.on_pointer_enter);
        push_event_handler::<PointerData>(&mut base, "onpointermove", spec.on_pointer_move);
        push_event_handler::<PointerData>(&mut base, "onpointerleave", spec.on_pointer_leave);
    }
    push_event_handler::<KeyboardData>(&mut base, "onkeydown", Some(on_key_down_base));

    let mut user = collect_user_attrs(spec.class, spec.style, spec.attributes);
    push_event_handler::<KeyboardData>(&mut user, "onkeydown", spec.on_key_down);
    let merged_content = merge_props(base, user);

    if spec.is_floating {
        let content_z_index = spec.surface.content_z_index();
        let mut wrapper_style = build_menu_wrapper_style(
            &spec.root,
            placement.as_ref(),
            readiness,
            content_z_index.as_deref(),
        );
        if !spec.is_open {
            if wrapper_style.contains("pointer-events: auto;") {
                wrapper_style =
                    wrapper_style.replace("pointer-events: auto;", "pointer-events: none;");
            } else if !wrapper_style.contains("pointer-events: none;") {
                wrapper_style.push_str(" pointer-events: none;");
            }
        }
        let mut wrapper_props = Vec::with_capacity(5);
        wrapper_props.push(Attribute::new("id", wrapper_id, None, false));
        wrapper_props.push(Attribute::new(
            "data-monoxus-floating-content-wrapper",
            "",
            None,
            false,
        ));
        wrapper_props.push(Attribute::new("style", wrapper_style, None, false));
        wrapper_props.push(Attribute::new(
            "data-positioning",
            readiness.positioning_state(),
            None,
            false,
        ));
        if is_presence_hidden {
            wrapper_props.push(Attribute::new("hidden", true, None, false));
        }

        if let MenuSurfaceChild::Floating(Some(child)) = spec.child {
            return child.call(FloatingContentChildProps::new(
                wrapper_props,
                merged_content,
            ));
        }

        rsx! {
            div {
                ..wrapper_props,
                div {
                    ..merged_content,
                    {spec.children}
                }
            }
        }
    } else {
        if let MenuSurfaceChild::Static(Some(child)) = spec.child {
            return child.call(merged_content);
        }

        rsx! {
            div {
                ..merged_content,
                {spec.children}
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MenuContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default)]
    pub side: Option<PlacementSide>,
    #[props(default)]
    pub align: Option<PlacementAlign>,
    #[props(default)]
    pub side_offset: Option<f32>,
    #[props(default)]
    pub align_offset: Option<f32>,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default = 0.0)]
    pub collision_padding: f32,
    #[props(default = 0.0)]
    pub arrow_padding: f32,
    #[props(default = StickyStrategy::Partial)]
    pub sticky: StickyStrategy,
    #[props(default = false)]
    pub hide_when_detached: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub escape_key_down_behavior: DismissBehavior,
    #[props(default)]
    pub interact_outside_behavior: DismissBehavior,
    #[props(default)]
    pub loop_focus: Option<bool>,
    #[props(default = false)]
    pub prevent_scroll: bool,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<MenuOutsideEvent>>,
    #[props(default)]
    pub on_focus_outside: Option<EventHandler<MenuOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<MenuOutsideEvent>>,
    #[props(default)]
    pub on_open_auto_focus: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<FloatingContentChildProps, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Floating root menu surface implementing WAI-ARIA `role="menu"`, focus, dismiss, typeahead, and geometry vars.
#[component]
pub fn MenuContent(props: MenuContentProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let surface = root.root_surface.clone();

    // Sync configurable surface options and non-reactive `CopyValue` callbacks (`Dioxus #5894`)
    {
        let resolved_id = props
            .id
            .clone()
            .unwrap_or_else(|| root.relationships.content_id().to_owned());
        let mut cid = surface.content_id;
        sync_signal(&mut cid, resolved_id);

        let resolved_anchor = root.resolved_anchor_id();
        let mut aid = surface.anchor_id;
        sync_signal(&mut aid, resolved_anchor);
        let mut ca_sig = surface.custom_anchor;
        sync_signal(&mut ca_sig, props.custom_anchor.clone());

        let default_side = match root.variant {
            MenuVariant::ContextMenu => PlacementSide::Right,
            _ => PlacementSide::Bottom,
        };
        let default_side_offset = match root.variant {
            MenuVariant::ContextMenu => crate::menu::MENU_CONTEXT_DEFAULT_SIDE_OFFSET,
            _ => crate::menu::MENU_DEFAULT_SIDE_OFFSET,
        };
        let next_side = props.side.unwrap_or(default_side);
        let next_align = props.align.unwrap_or(PlacementAlign::Start);
        let next_side_offset = props.side_offset.unwrap_or(default_side_offset);
        let next_align_offset = props.align_offset.unwrap_or(0.0);

        let mut side_sig = surface.side;
        sync_signal(&mut side_sig, next_side);
        let mut align_sig = surface.align;
        sync_signal(&mut align_sig, next_align);
        let mut so_sig = surface.side_offset;
        sync_signal(&mut so_sig, next_side_offset);
        let mut ao_sig = surface.align_offset;
        sync_signal(&mut ao_sig, next_align_offset);
        let mut ac_sig = surface.avoid_collisions;
        sync_signal(&mut ac_sig, props.avoid_collisions);
        let mut cp_sig = surface.collision_padding;
        sync_signal(&mut cp_sig, props.collision_padding);
        let mut ap_sig = surface.arrow_padding;
        sync_signal(&mut ap_sig, props.arrow_padding);
        let mut st_sig = surface.sticky;
        sync_signal(&mut st_sig, props.sticky);
        let mut hwd_sig = surface.hide_when_detached;
        sync_signal(&mut hwd_sig, props.hide_when_detached);
        let mut fm_sig = surface.force_mount;
        sync_signal(&mut fm_sig, props.force_mount);
        let mut km_sig = surface.keep_mounted;
        sync_signal(&mut km_sig, props.keep_mounted);
        let mut eb_sig = surface.escape_key_down_behavior;
        sync_signal(&mut eb_sig, props.escape_key_down_behavior);
        let mut ob_sig = surface.interact_outside_behavior;
        sync_signal(&mut ob_sig, props.interact_outside_behavior);
        let effective_loop = props.loop_focus.unwrap_or_else(|| *root.loop_focus.read());
        let mut ps_sig = surface.prevent_scroll;
        sync_signal(&mut ps_sig, props.prevent_scroll);
        let mut lf_sig = surface.loop_focus;
        sync_signal(&mut lf_sig, effective_loop);
        if let Some(d) = props.dir {
            let mut dir_sig = root.dir;
            sync_signal(&mut dir_sig, d);
        }

        let mut esc = surface.on_escape_key_down;
        esc.set(props.on_escape_key_down);
        let mut pd = surface.on_pointer_down_outside;
        pd.set(props.on_pointer_down_outside);
        let mut fo = surface.on_focus_outside;
        fo.set(props.on_focus_outside);
        let mut io = surface.on_interact_outside;
        io.set(props.on_interact_outside);
        let mut oa = surface.on_open_auto_focus;
        oa.set(props.on_open_auto_focus);
        let mut ca = surface.on_close_auto_focus;
        ca.set(props.on_close_auto_focus);
    }

    let is_open = root.is_open();
    let labelledby = match root.variant {
        MenuVariant::ContextMenu => None,
        _ => Some(root.trigger_id.read().clone()),
    };

    render_menu_surface(MenuSurfaceViewSpec {
        root,
        surface,
        parent_surface: None,
        close_this_submenu: None,
        is_floating: true,
        is_open,
        part: MenuPart::Content,
        labelledby,
        default_static_side: PlacementSide::Bottom,
        hide_when_detached: props.hide_when_detached,
        class: props.class,
        style: props.style,
        on_key_down: props.on_key_down,
        on_pointer_enter: None,
        on_pointer_move: None,
        on_pointer_leave: None,
        child: MenuSurfaceChild::Floating(props.child),
        attributes: props.attributes,
        children: props.children,
    })
}
