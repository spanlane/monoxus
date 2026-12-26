use std::borrow::Cow;
use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_bool_data_attr},
    shared::{ScopeHandle, use_direction_context, use_stable_id},
    state::{ControllableConfig, use_controllable_signal_config},
};

use super::TabsContext;
use crate::tabs::{
    runtime::use_tabs_runtime_controllable,
    state::Tabs,
    types::{TabsActivationMode, TabsDirection, TabsOrientation},
};

#[derive(Clone, PartialEq, Props)]
pub struct TabsRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(default)]
    pub orientation: Option<TabsOrientation>,
    #[props(default)]
    pub dir: Option<TabsDirection>,
    #[props(default)]
    pub activation_mode: Option<TabsActivationMode>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn TabsRoot(props: TabsRootProps) -> Element {
    let TabsRootProps {
        id,
        class,
        style,
        value,
        default_value,
        on_value_change,
        on_value_change_details,
        agent,
        orientation,
        dir,
        activation_mode,
        disabled,
        child,
        attributes,
        children,
    } = props;
    let resolved_dir = use_direction_context(dir.map(Into::into));
    let tabs_dir = TabsDirection::from(resolved_dir);
    let has_explicit_default = default_value.is_some();
    let value_ctl = use_controllable_signal_config(
        ControllableConfig::new(value, default_value.unwrap_or_default())
            .with_explicit_default(has_explicit_default)
            .with_on_change(on_value_change)
            .with_on_change_details(on_value_change_details)
            .with_component("TabsRoot")
            .with_prop("value"),
    );
    let val_signal = value_ctl.signal();
    let scope_id = use_stable_id(id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("tabs").child(scope_id);

    let mut tabs_def = Tabs::new(scope, val_signal())
        .with_direction(tabs_dir)
        .with_disabled(disabled);
    if let Some(o) = orientation {
        tabs_def = tabs_def.with_orientation(o);
    }
    if let Some(am) = activation_mode {
        tabs_def = tabs_def.with_activation_mode(am);
    }

    let runtime = use_tabs_runtime_controllable(tabs_def, value_ctl);
    runtime.set_root_activation_mode(activation_mode);

    use_context_provider(|| TabsContext {
        runtime: runtime.clone(),
        value: val_signal,
        on_value_change,
    });

    let root_attrs = runtime.root();
    let active_now = runtime.active_value();
    let reveals: Vec<String> = runtime
        .roving()
        .registry
        .read()
        .iter()
        .map(|entry| entry.key().clone())
        .filter(|k| k != &active_now)
        .collect();
    let agent_label = root_attrs.id().to_string();
    let agent_rt_dispatch = runtime.clone();
    let agent_rt_reader = runtime.clone();
    use_agent_surface(
        agent.as_ref(),
        SurfaceMetaDefaults::new().with_reveals(reveals),
        || {
            AgentSurface::new("tabs", agent_label)
                .with_disabled(disabled)
                .with_snapshot(
                    ComponentSnapshot::new().with_field("value", SnapshotValue::text(active_now)),
                )
                .with_actions(vec![
                    ActionDescriptor::new("select", "Select a tab by value", true),
                    ActionDescriptor::new("set", "Set active tab value", true),
                ])
        },
        || {
            Rc::new(move |dispatch| match dispatch.action.as_str() {
                "select" | "set" => {
                    let Some(SnapshotValue::Text(val)) = dispatch.args.get("value") else {
                        return DispatchExecResult::ok()
                            .with_host_error("missing or invalid string argument 'value'");
                    };
                    let outcome = agent_rt_dispatch.select_tab_with_context(val, dispatch.ctx);
                    let mut res = DispatchExecResult::ok().with_canceled(outcome.is_canceled());
                    if !outcome.is_canceled() {
                        res = res.with_expected("value", SnapshotValue::text(val.clone()));
                    }
                    res
                }
                other => DispatchExecResult::ok()
                    .with_host_error(format!("unknown tabs action '{other}'")),
            })
        },
        || {
            Rc::new(move || {
                ComponentSnapshot::new().with_field(
                    "value",
                    SnapshotValue::text(agent_rt_reader.active_value_peek()),
                )
            })
        },
    );

    let mut base = Vec::with_capacity(6);
    base.push(Attribute::new(
        "id",
        root_attrs.id().to_string(),
        None,
        false,
    ));
    base.push(Attribute::new("dir", resolved_dir.as_str(), None, false));
    base.push(Attribute::new(
        "data-orientation",
        root_attrs.data_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-activation-direction",
        root_attrs.data_activation_direction(),
        None,
        false,
    ));
    push_bool_data_attr(&mut base, "data-disabled", root_attrs.is_disabled());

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
