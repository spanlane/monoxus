use dioxus::prelude::*;
use monoxus::foundation::{
        overlay::{
            FloatingLayer, FloatingPlacement, FloatingReadiness, PlacementAlign, PlacementSide,
            PortalHost,
        },
        shared::ScopeHandle,
        state::DataState,
    };
use monoxus_dom_overlays::tooltip::{Tooltip, TooltipProvider, use_tooltip_provider_runtime, use_tooltip_runtime};

const CARD_STYLE: &str = "display: grid; gap: 1rem; padding: 1.25rem; border-radius: 0.75rem; border: 1px solid #a5f3fc; background-color: white; box-shadow: 0 10px 30px rgba(8, 145, 178, 0.08);";
const MUTED_STYLE: &str = "margin: 0; color: #0f766e;";
const CANVAS_STYLE: &str = "position: relative; min-height: 15rem; padding: 1.25rem; border-radius: 0.85rem; border: 1px dashed #67e8f9; background: linear-gradient(135deg, #ecfeff, #f0fdfa);";
const TOOLTIP_PLAYGROUND_CSS: &str = r#"
@keyframes monoxus-tooltip-content-in {
    from {
        opacity: 0;
        transform: translate3d(var(--monoxus-tooltip-motion-x), var(--monoxus-tooltip-motion-y), 0) scale(0.96);
    }

    to {
        opacity: 1;
        transform: translate3d(0, 0, 0) scale(1);
    }
}

@keyframes monoxus-tooltip-content-out {
    from {
        opacity: 1;
        transform: translate3d(0, 0, 0) scale(1);
    }

    to {
        opacity: 0;
        transform: translate3d(var(--monoxus-tooltip-motion-x), var(--monoxus-tooltip-motion-y), 0) scale(0.96);
    }
}

[data-playground-tooltip-content='true'] {
    --monoxus-tooltip-motion-x: 0px;
    --monoxus-tooltip-motion-y: -6px;
    transform-origin: var(--radix-tooltip-content-transform-origin, var(--monoxus-tooltip-transform-origin-x, 0px) var(--monoxus-tooltip-transform-origin-y, 0px));
}

[data-playground-tooltip-content='true'][data-side='top'] {
    --monoxus-tooltip-motion-y: 6px;
}

[data-playground-tooltip-content='true'][data-side='bottom'] {
    --monoxus-tooltip-motion-y: -6px;
}

[data-playground-tooltip-content='true'][data-side='left'] {
    --monoxus-tooltip-motion-x: 6px;
    --monoxus-tooltip-motion-y: 0px;
}

[data-playground-tooltip-content='true'][data-side='right'] {
    --monoxus-tooltip-motion-x: -6px;
    --monoxus-tooltip-motion-y: 0px;
}

[data-playground-tooltip-content='true'][data-state='open'][data-positioning-state='positioned'] {
    animation: monoxus-tooltip-content-in 180ms cubic-bezier(0.16, 1, 0.3, 1);
}

[data-playground-tooltip-content='true'][data-state='closed'] {
    animation: monoxus-tooltip-content-out 200ms cubic-bezier(0.16, 1, 0.3, 1) forwards;
}
"#;

#[derive(Clone, PartialEq, Props)]
pub struct TooltipPlaygroundProps {
    #[props(default)]
    pub delay_duration_ms: Option<u64>,
    #[props(default)]
    pub disable_hoverable_content: Option<bool>,
}

#[component]
pub fn TooltipPlayground(props: TooltipPlaygroundProps) -> Element {
    let delay = props.delay_duration_ms.unwrap_or(450);
    let first_open = use_signal(|| false);
    let second_open = use_signal(|| false);
    let provider = TooltipProvider::new(ScopeHandle::root("playground").child("tooltip-provider"))
        .with_delay_duration_ms(delay)
        .with_skip_delay_duration_ms(600)
        .with_close_on_trigger_click(true)
        .with_ignore_non_keyboard_focus(true)
        .with_disable_hoverable_content(props.disable_hoverable_content.unwrap_or(false));
    let provider_runtime = use_tooltip_provider_runtime(provider.clone());
    let first = use_tooltip_runtime(
        Tooltip::new(
            ScopeHandle::root("playground").child("tooltip-first"),
            first_open(),
        )
        .with_trigger_id("tooltip-trigger")
        .with_content_id("tooltip-content")
        .with_arrow_id("tooltip-arrow")
        .with_provider(provider.clone())
        .with_portal_host(PortalHost::inline())
        .with_floating(
            FloatingLayer::new(PlacementSide::Top)
                .with_align(PlacementAlign::Start)
                .with_side_offset(8.0),
        ),
        Some(provider_runtime.clone()),
        move |next_open| {
            let mut first_open = first_open;
            first_open.set(next_open);
        },
    );
    let second = use_tooltip_runtime(
        Tooltip::new(
            ScopeHandle::root("playground").child("tooltip-second"),
            second_open(),
        )
        .with_trigger_id("tooltip-trigger-2")
        .with_content_id("tooltip-content-2")
        .with_provider(provider.clone())
        .with_portal_host(PortalHost::inline())
        .with_floating(
            FloatingLayer::new(PlacementSide::Right)
                .with_align(PlacementAlign::Center)
                .with_side_offset(10.0),
        ),
        Some(provider_runtime.clone()),
        move |next_open| {
            let mut second_open = second_open;
            second_open.set(next_open);
        },
    );
    let first_placement = first.placement();
    let second_placement = second.placement();

    let first_root = first.root();
    let first_trigger = first.trigger();
    let first_content = first.content();
    let first_arrow = first.arrow();
    let second_root = second.root();
    let second_trigger = second.trigger();
    let second_content = second.content();
    let second_arrow = second.arrow();

    let provider_delay = format!(
        "{}ms / {}ms",
        provider.delay_duration_ms(),
        provider.skip_delay_duration_ms()
    );
    let active_tooltip = provider_runtime
        .active_tooltip_id()
        .unwrap_or_else(|| String::from("none"));
    let provider_phase = if provider_runtime.opens_instantly() {
        "instant"
    } else {
        "delayed"
    };
    let first_positioning_state = first.content_positioning_state();
    let first_css_custom_properties = first.content_css_custom_properties();
    let second_positioning_state = second.content_positioning_state();
    let second_css_custom_properties = second.content_css_custom_properties();

    let (first_wrapper_style, first_ref_hidden_str) = if first_positioning_state == "positioned" {
        if let Some(ref p) = first_placement {
            let w_pos_style = p.wrapper_style(FloatingReadiness::Ready, Some("20"));
            let ref_hidden = if p.reference_hidden() {
                "true"
            } else {
                "false"
            };
            (w_pos_style, ref_hidden)
        } else {
            (
                FloatingReadiness::wrapper_measuring_style(Some("20")),
                "false",
            )
        }
    } else {
        (
            FloatingReadiness::wrapper_measuring_style(Some("20")),
            "false",
        )
    };
    let (second_wrapper_style, second_ref_hidden_str) = if second_positioning_state == "positioned"
    {
        if let Some(ref p) = second_placement {
            let w_pos_style = p.wrapper_style(FloatingReadiness::Ready, Some("20"));
            let ref_hidden = if p.reference_hidden() {
                "true"
            } else {
                "false"
            };
            (w_pos_style, ref_hidden)
        } else {
            (
                FloatingReadiness::wrapper_measuring_style(Some("20")),
                "false",
            )
        }
    } else {
        (
            FloatingReadiness::wrapper_measuring_style(Some("20")),
            "false",
        )
    };

    let first_content_style = tooltip_content_style(
        "#0f172a",
        "#ffffff",
        first_content.data_state(),
        first_css_custom_properties.as_str(),
    );
    let second_content_style = tooltip_content_style(
        "#115e59",
        "#ffffff",
        second_content.data_state(),
        second_css_custom_properties.as_str(),
    );
    let first_arrow_style = tooltip_arrow_style(first_placement.as_ref(), "#0f172a");
    let second_arrow_style = tooltip_arrow_style(second_placement.as_ref(), "#115e59");

    rsx! {
        div {
            style: "min-height: 100vh; padding: 1rem;",
            section {
                style: CARD_STYLE,
                style { "{TOOLTIP_PLAYGROUND_CSS}" }
                h2 {
                    style: "margin: 0;",
                    "Tooltip"
                }
                p {
                    style: MUTED_STYLE,
                    "Two tooltip roots share one "
                    code { "TooltipProvider" }
                    " contract and one "
                    code { "use_tooltip_provider_runtime" }
                    " controller. Delay, skip-delay, grouped-trigger coordination, and close-on-click now live in primitive-owned runtime surfaces, and this playground now serves as the live-proof harness for them."
                }
                div {
                    style: "display: grid; gap: 1rem;",
                    ul {
                        style: "margin: 0; padding-left: 1.25rem; color: #0f766e;",
                        li {
                            "provider id: "
                            code { "{provider.id()}" }
                        }
                        li {
                            "delay / skip delay: "
                            code { "{provider_delay}" }
                        }
                        li {
                            "close on trigger click: "
                            code { "{provider.close_on_trigger_click()}" }
                        }
                        li {
                            "ignore non-keyboard focus: "
                            code { "{provider.ignore_non_keyboard_focus()}" }
                        }
                        li {
                            "content autofocus suppressed: "
                            code { "{first.content().autofocus_suppressed()}" }
                        }
                        li {
                            "active tooltip: "
                            code { "{active_tooltip}" }
                            " / provider phase: "
                            code { "{provider_phase}" }
                        }
                        li {
                            "first positioning: "
                            code { "{first_positioning_state}" }
                            " / second positioning: "
                            code { "{second_positioning_state}" }
                        }
                    }
                    div {
                        style: CANVAS_STYLE,
                        div {
                            id: first_root.id(),
                            "data-state": first_root.data_state().as_str(),
                            style: "position: absolute; left: 24px; top: 72px;",
                            button {
                                id: first_trigger.id(),
                                "data-gui-test-id": "tooltip-trigger",
                                r#type: "button",
                                aria_describedby: first_trigger.aria_describedby(),
                                "data-state": first_trigger.data_state().as_str(),
                                onmounted: first.mount_trigger(),
                                onpointerdown: first.trigger_pointer_down(),
                                onclick: first.trigger_click(),
                                onmouseenter: first.trigger_pointer_enter(),
                                onmouseleave: first.trigger_pointer_leave(),
                                onfocus: first.trigger_focus(),
                                onblur: first.trigger_blur(),
                                onkeydown: first.escape_keydown(),
                                style: "padding: 0.6rem 0.85rem; border: 1px solid #06b6d4; border-radius: 0.65rem; background-color: white; color: #0f766e; font-weight: 600; cursor: pointer;",
                                "Primary trigger"
                            }
                        }
                        div {
                            id: second_root.id(),
                            "data-state": second_root.data_state().as_str(),
                            style: "position: absolute; left: 168px; top: 72px;",
                            button {
                                id: second_trigger.id(),
                                r#type: "button",
                                aria_describedby: second_trigger.aria_describedby(),
                                "data-state": second_trigger.data_state().as_str(),
                                onmounted: second.mount_trigger(),
                                onpointerdown: second.trigger_pointer_down(),
                                onclick: second.trigger_click(),
                                onmouseenter: second.trigger_pointer_enter(),
                                onmouseleave: second.trigger_pointer_leave(),
                                onfocus: second.trigger_focus(),
                                onblur: second.trigger_blur(),
                                onkeydown: second.escape_keydown(),
                                style: "padding: 0.6rem 0.85rem; border: 1px solid #06b6d4; border-radius: 0.65rem; background-color: white; color: #0f766e; font-weight: 600; cursor: pointer;",
                                "Shared provider trigger"
                            }
                        }
                        if first.should_render_content() {
                            div {
                                id: first_content.wrapper_id(),
                                "data-monoxus-floating-content-wrapper": "",
                                style: "{first_wrapper_style}",
                                "data-reference-hidden": "{first_ref_hidden_str}",

                                div {
                                    id: first_content.id(),
                                    "data-gui-test-id": "tooltip-content",
                                    role: first_content.role(),
                                    "data-state": first_content.data_state().as_str(),
                                    "data-side": first_content.data_side(),
                                    "data-align": first_content.data_align(),
                                    "data-positioning-state": first_positioning_state,
                                    "data-playground-tooltip-content": "true",
                                    onmounted: first.mount_content(),
                                    onmouseenter: first.content_pointer_enter(),
                                    onmouseleave: first.content_pointer_leave(),
                                    style: first_content_style.clone(),
                                    div {
                                        id: first_arrow.id(),
                                        "data-gui-test-id": "tooltip-arrow",
                                        "data-state": first_arrow.data_state().as_str(),
                                        "data-side": first_arrow.data_side(),
                                        "data-align": first_arrow.data_align(),
                                        style: first_arrow_style,
                                    }
                                    strong {
                                        style: "min-width: 0; overflow-wrap: anywhere;",
                                        "Delayed provider open"
                                    }
                                    p {
                                        style: "margin: 0; color: #cffafe; min-width: 0; overflow-wrap: anywhere;",
                                        "Shared provider id: "
                                        code {
                                            style: "min-width: 0; overflow-wrap: anywhere;",
                                            "{first_trigger.provider_id().unwrap_or(\"none\")}"
                                        }
                                    }
                                }
                            }
                        }
                        if second.should_render_content() {
                            div {
                                id: second_content.wrapper_id(),
                                "data-monoxus-floating-content-wrapper": "",
                                style: "{second_wrapper_style}",
                                "data-reference-hidden": "{second_ref_hidden_str}",

                                div {
                                    id: second_content.id(),
                                    role: second_content.role(),
                                    "data-state": second_content.data_state().as_str(),
                                    "data-side": second_content.data_side(),
                                    "data-align": second_content.data_align(),
                                    "data-positioning-state": second_positioning_state,
                                    "data-playground-tooltip-content": "true",
                                    onmounted: second.mount_content(),
                                    onmouseenter: second.content_pointer_enter(),
                                    onmouseleave: second.content_pointer_leave(),
                                    style: second_content_style.clone(),
                                    div {
                                        id: second_arrow.id(),
                                        "data-state": second_arrow.data_state().as_str(),
                                        "data-side": second_arrow.data_side(),
                                        "data-align": second_arrow.data_align(),
                                        style: second_arrow_style,
                                    }
                                    strong {
                                        style: "min-width: 0; overflow-wrap: anywhere;",
                                        "Skip-delay instant handoff"
                                    }
                                    p {
                                        style: "margin: 0; color: #ccfbf1; min-width: 0; overflow-wrap: anywhere;",
                                        "Move from the first trigger to this one within the skip-delay window to observe grouped-provider instant open. The content stays descriptive and unfocused while rendered through "
                                        code {
                                            style: "min-width: 0; overflow-wrap: anywhere;",
                                            "aria-describedby"
                                        }
                                        ", and Step 4 now keeps the closing lane mounted long enough for Step 5 animate-out proof."
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn tooltip_content_style(
    background: &str,
    foreground: &str,
    state: &DataState,
    css_custom_properties: &str,
) -> String {
    let mut style = format!(
        "position: relative; width: 184px; max-width: calc(100vw - 2rem); padding: 0.7rem 0.85rem; border-radius: 0.7rem; background-color: {background}; color: {foreground}; box-sizing: border-box; display: grid; grid-template-columns: minmax(0, 1fr); gap: 0.45rem;"
    );

    style.push_str(css_custom_properties);
    style.push_str(
        " transform-origin: var(--radix-tooltip-content-transform-origin, var(--monoxus-tooltip-transform-origin-x, 0px) var(--monoxus-tooltip-transform-origin-y, 0px)); will-change: opacity, transform;",
    );
    if let DataState::Closed = state {
        style.push_str(" pointer-events: none;");
    }

    style
}

fn tooltip_arrow_style(placement: Option<&FloatingPlacement>, background: &str) -> String {
    const ARROW_SIZE_REM: f32 = 0.75;
    const ARROW_SIZE_PX: f32 = 12.0;
    const ARROW_HALF_PX: f32 = ARROW_SIZE_PX / 2.0;

    let mut style = format!(
        "position: absolute; width: {ARROW_SIZE_REM}rem; height: {ARROW_SIZE_REM}rem; rotate: 45deg; background-color: {background}; pointer-events: none; display: block; left: auto; right: auto; top: auto; bottom: auto;"
    );
    let Some(placement) = placement else {
        style.push_str(" display: none;");
        return style;
    };
    if placement.arrow().hidden() {
        style.push_str(" display: none;");
        return style;
    }

    match placement.side() {
        PlacementSide::Bottom => {
            if let Some(center_x) = placement.arrow().x() {
                style.push_str(&format!(
                    " left: {}px; top: -{}px;",
                    center_x - ARROW_HALF_PX,
                    ARROW_HALF_PX
                ));
            }
        }
        PlacementSide::Top => {
            if let Some(center_x) = placement.arrow().x() {
                style.push_str(&format!(
                    " left: {}px; bottom: -{}px;",
                    center_x - ARROW_HALF_PX,
                    ARROW_HALF_PX
                ));
            }
        }
        PlacementSide::Right | PlacementSide::InlineEnd => {
            if let Some(center_y) = placement.arrow().y() {
                style.push_str(&format!(
                    " left: -{}px; top: {}px;",
                    ARROW_HALF_PX,
                    center_y - ARROW_HALF_PX
                ));
            }
        }
        PlacementSide::Left | PlacementSide::InlineStart => {
            if let Some(center_y) = placement.arrow().y() {
                style.push_str(&format!(
                    " right: -{}px; top: {}px;",
                    ARROW_HALF_PX,
                    center_y - ARROW_HALF_PX
                ));
            }
        }
    }

    style
}
