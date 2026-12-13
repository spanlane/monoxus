use std::borrow::Cow;

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::shared::{ScopeHandle, use_stable_id};
use crate::tooltip::{
    components::TooltipProviderContext, runtime::use_tooltip_provider_runtime,
    state::TooltipProvider as TooltipProviderDef,
};

#[derive(Props, Clone, PartialEq)]
pub struct TooltipProviderProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = TooltipProviderDef::DEFAULT_DELAY_DURATION_MS)]
    pub delay_duration: u64,
    #[props(default = TooltipProviderDef::DEFAULT_SKIP_DELAY_DURATION_MS)]
    pub skip_delay_duration: u64,
    #[props(default = false)]
    pub disable_hoverable_content: bool,
    #[props(default = true)]
    pub close_on_trigger_click: bool,
    #[props(default = true)]
    pub ignore_non_keyboard_focus: bool,
    pub children: Element,
}

#[component]
pub fn TooltipProvider(props: TooltipProviderProps) -> Element {
    let scope_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("tooltip").child(scope_id);

    let provider_def = TooltipProviderDef::new(scope)
        .with_delay_duration_ms(props.delay_duration)
        .with_skip_delay_duration_ms(props.skip_delay_duration)
        .with_disable_hoverable_content(props.disable_hoverable_content)
        .with_close_on_trigger_click(props.close_on_trigger_click)
        .with_ignore_non_keyboard_focus(props.ignore_non_keyboard_focus);

    let runtime = use_tooltip_provider_runtime(provider_def);
    let mut runtime_sig = use_signal(|| runtime.clone());
    if runtime_sig.peek().provider() != runtime.provider() {
        runtime_sig.set(runtime);
    }

    use_context_provider(|| TooltipProviderContext {
        runtime: runtime_sig,
    });

    rsx! {
        {props.children}
    }
}
