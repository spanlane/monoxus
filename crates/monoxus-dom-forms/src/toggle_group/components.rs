use std::borrow::Cow;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_core::field::try_use_field_context;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    browser::focus::use_composite_focus_out,
    compose::{
        MergePropsConfig, collect_user_attrs, extract_aria_invalid_and_describedby,
        merge_props_with_config, push_attr_opt, push_event_handler,
        resolve_invalid_and_describedby,
    },
    shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
    state::sync_signal,
};

use super::{
    runtime::{
        ToggleGroupContext, provide_toggle_group_context, use_toggle_group_runtime_with_details,
    },
    types::{ToggleGroupMode, ToggleGroupOrientation},
};

#[derive(Props, Clone, PartialEq)]
pub struct ToggleGroupRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub r#type: ToggleGroupMode,
    #[props(default = false)]
    pub multiple: bool,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    #[props(default)]
    pub values: Option<Vec<String>>,
    #[props(default)]
    pub default_values: Option<Vec<String>>,
    #[props(default)]
    pub on_values_change: Option<EventHandler<Vec<String>>>,
    #[props(default)]
    pub on_values_change_details: Option<EventHandler<ChangeEvent<Vec<String>>>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default)]
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    #[props(default = true)]
    pub roving_focus: bool,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default)]
    pub orientation: ToggleGroupOrientation,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default, into)]
    pub role: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn ToggleGroupRoot(props: ToggleGroupRootProps) -> Element {
    let field_ctx = try_use_field_context();
    let toolbar_ctx = monoxus_core::toolbar::try_use_toolbar_context();
    let toolbar_group_ctx = monoxus_core::toolbar::try_use_toolbar_group_context();
    let in_toolbar = toolbar_ctx.is_some();
    let effective_disabled = props.disabled
        || field_ctx.is_some_and(|f| f.is_disabled())
        || toolbar_ctx.as_ref().is_some_and(|t| t.runtime.is_disabled())
        || toolbar_group_ctx.is_some_and(|g| g.is_disabled());
    let effective_roving_focus = if in_toolbar {
        false
    } else {
        props.roving_focus
    };

    let resolved_dir = use_direction_context(props.dir);
    let scope_id = use_stable_id(props.id.clone().map(Cow::Owned)).into_owned();
    let initial_root_dom_id = props.id.clone().unwrap_or_else(|| {
        ScopeHandle::root("toggle-group")
            .child(scope_id.clone())
            .qualify("root")
    });

    let extracted = extract_aria_invalid_and_describedby(props.attributes);
    let field_describedby = field_ctx.and_then(|f| f.aria_describedby(None));
    let (effective_invalid, effective_describedby) = resolve_invalid_and_describedby(
        props.invalid,
        extracted.aria_invalid,
        field_ctx.map(|f| f.is_invalid()),
        false,
        props.aria_describedby.as_deref(),
        extracted.aria_describedby.as_deref(),
        field_describedby.as_deref(),
    );

    let effective_mode = if props.multiple {
        ToggleGroupMode::Multiple
    } else {
        props.r#type
    };

    let mut runtime = use_toggle_group_runtime_with_details(
        effective_mode,
        props.value.clone(),
        props.default_value.clone(),
        props.on_value_change,
        props.on_value_change_details,
        props.values.clone(),
        props.default_values.clone(),
        props.on_values_change,
        props.on_values_change_details,
        props.orientation,
        resolved_dir,
        effective_roving_focus,
        props.loop_focus,
        effective_disabled,
        scope_id,
        initial_root_dom_id,
    );
    sync_signal(&mut runtime.invalid, effective_invalid);

    provide_toggle_group_context(ToggleGroupContext {
        runtime: runtime.clone(),
    });

    let root_attrs = runtime
        .root_attributes(None)
        .with_invalid(effective_invalid)
        .with_aria_describedby(effective_describedby);
    let resolved_id = props
        .id
        .clone()
        .unwrap_or_else(|| root_attrs.id().to_string());
    runtime.roving.set_root_dom_id(&resolved_id);

    let agent_rt_surface = runtime.clone();
    let agent_rt_dispatch = runtime.clone();
    let agent_rt_reader = runtime.clone();
    let agent_label = resolved_id.clone();
    use_agent_surface(
        props.agent.as_ref(),
        SurfaceMetaDefaults::new(),
        || {
            let snap = match *agent_rt_surface.mode.peek() {
                ToggleGroupMode::Single => ComponentSnapshot::new().with_field(
                    "value",
                    SnapshotValue::text(
                        agent_rt_surface
                            .values_ctl
                            .peek()
                            .into_iter()
                            .next()
                            .unwrap_or_default(),
                    ),
                ),
                ToggleGroupMode::Multiple => ComponentSnapshot::new().with_field(
                    "values",
                    SnapshotValue::List(
                        agent_rt_surface
                            .values_ctl
                            .peek()
                            .into_iter()
                            .map(SnapshotValue::Text)
                            .collect(),
                    ),
                ),
            };
            AgentSurface::new("toggle-group", agent_label)
                .with_disabled(effective_disabled)
                .with_snapshot(snap)
                .with_actions(vec![
                    ActionDescriptor::new("toggle", "Toggle an item in the toggle group", true),
                    ActionDescriptor::new("set", "Set toggle group selection", true),
                ])
        },
        || {
            Rc::new(move |dispatch| match dispatch.action.as_str() {
                "toggle" => {
                    let Some(SnapshotValue::Text(val)) = dispatch.args.get("value") else {
                        return DispatchExecResult::ok()
                            .with_host_error("missing or invalid string argument 'value'");
                    };
                    let outcome = agent_rt_dispatch.toggle_item_with_context(val, dispatch.ctx);
                    DispatchExecResult::ok().with_canceled(outcome.is_canceled())
                }
                "set" => match *agent_rt_dispatch.mode.peek() {
                    ToggleGroupMode::Single => {
                        let Some(SnapshotValue::Text(val)) = dispatch.args.get("value") else {
                            return DispatchExecResult::ok()
                                .with_host_error("missing or invalid string argument 'value'");
                        };
                        let outcome = agent_rt_dispatch
                            .set_single_value_with_context(val.clone(), dispatch.ctx);
                        let mut res = DispatchExecResult::ok().with_canceled(outcome.is_canceled());
                        if !outcome.is_canceled() {
                            res = res.with_expected("value", SnapshotValue::text(val.clone()));
                        }
                        res
                    }
                    ToggleGroupMode::Multiple => {
                        let Some(SnapshotValue::List(items)) = dispatch
                            .args
                            .get("values")
                            .or_else(|| dispatch.args.get("value"))
                        else {
                            return DispatchExecResult::ok()
                                .with_host_error("missing or invalid list argument 'values'");
                        };
                        let mut next = Vec::with_capacity(items.len());
                        for item in items {
                            let SnapshotValue::Text(s) = item else {
                                return DispatchExecResult::ok()
                                    .with_host_error("all elements of 'values' must be strings");
                            };
                            next.push(s.clone());
                        }
                        let expected: Vec<SnapshotValue> =
                            next.iter().cloned().map(SnapshotValue::Text).collect();
                        let outcome =
                            agent_rt_dispatch.set_values_with_context(next, dispatch.ctx);
                        let mut res = DispatchExecResult::ok().with_canceled(outcome.is_canceled());
                        if !outcome.is_canceled() {
                            res = res.with_expected("values", SnapshotValue::List(expected));
                        }
                        res
                    }
                },
                other => DispatchExecResult::ok()
                    .with_host_error(format!("unknown toggle-group action '{other}'")),
            })
        },
        || {
            Rc::new(move || match *agent_rt_reader.mode.peek() {
                ToggleGroupMode::Single => ComponentSnapshot::new().with_field(
                    "value",
                    SnapshotValue::text(
                        agent_rt_reader
                            .values_ctl
                            .try_peek_cloned()
                            .unwrap_or_default()
                            .into_iter()
                            .next()
                            .unwrap_or_default(),
                    ),
                ),
                ToggleGroupMode::Multiple => ComponentSnapshot::new().with_field(
                    "values",
                    SnapshotValue::List(
                        agent_rt_reader
                            .values_ctl
                            .try_peek_cloned()
                            .unwrap_or_default()
                            .into_iter()
                            .map(SnapshotValue::Text)
                            .collect(),
                    ),
                ),
            })
        },
    );
    let (handle_focus_in, handle_focus_out) =
        use_composite_focus_out(vec![resolved_id.clone()], props.on_focus_out);
    let resolved_role = props
        .role
        .clone()
        .unwrap_or_else(|| root_attrs.role().to_string());

    let mut base = Vec::with_capacity(12);
    base.push(Attribute::new("id", resolved_id, None, false));
    base.push(Attribute::new("role", resolved_role, None, false));
    base.push(Attribute::new("dir", root_attrs.dir, None, false));
    push_attr_opt(&mut base, "aria-invalid", root_attrs.aria_invalid);
    push_attr_opt(&mut base, "aria-describedby", root_attrs.aria_describedby);
    base.push(Attribute::new(
        "data-orientation",
        root_attrs.data_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-multiple", root_attrs.data_multiple);
    push_attr_opt(&mut base, "data-disabled", root_attrs.data_disabled);
    push_attr_opt(&mut base, "data-invalid", root_attrs.data_invalid);
    base.push(Attribute::new(
        "data-toggle-group-root",
        root_attrs.data_toggle_group_root,
        None,
        false,
    ));
    push_event_handler(&mut base, "onfocusin", Some(handle_focus_in));
    push_event_handler(&mut base, "onfocusout", Some(handle_focus_out));

    let user = collect_user_attrs(props.class, props.style, extracted.rest);
    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &["onfocusin", "onfocusout"],
        },
    );

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
