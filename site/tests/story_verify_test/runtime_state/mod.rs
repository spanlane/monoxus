mod command_navigation_layout;
mod control_effectiveness;
mod datetime;
mod disclosure_inputs;
mod forms;
mod menus_navigation;
mod overlays_drawers;
mod slider_otp_display;

use dioxus::prelude::*;
use storybooxus::storycore::ControlValue;
use storybooxus::{StoryContext, StoryStage};

use crate::story;

fn render_stage(story: &storybooxus::ErasedStory) -> String {
    #[derive(Clone, PartialEq, Props)]
    struct P {
        story: storybooxus::ErasedStory,
    }
    let mut vdom = VirtualDom::new_with_props(
        |p: P| {
            rsx! {
                StoryStage {
                    story: p.story,
                    embed: storybooxus::storycore::EmbedMode::Preview,
                }
            }
        },
        P {
            story: story.clone(),
        },
    );
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

fn render_ctx_html(ctx: &StoryContext) -> String {
    #[derive(Clone, PartialEq, Props)]
    struct P {
        ctx: StoryContext,
    }
    let mut vdom = VirtualDom::new_with_props(|p: P| p.ctx.render(), P { ctx: ctx.clone() });
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn stateful_stories_inspect_and_reset_runtime_state() {
    disclosure_inputs::verify();
    forms::verify();
    overlays_drawers::verify();
    menus_navigation::verify();
    slider_otp_display::verify();
    command_navigation_layout::verify();
    datetime::verify();
}

#[test]
fn stage_ssr_render_contracts_for_pilot_stories() {
    // button default + pending + focusable_when_disabled
    let btn = story("button");
    let html = render_stage(&btn);
    assert!(html.contains("aria-[busy=true]:cursor-wait"), "{html}");
    assert!(html.contains(">Continue<"), "{html}");
    assert!(!html.contains("animate-spin"), "{html}");

    let ctx = StoryContext::headless(btn.instantiate());
    ctx.set_control("pending", ControlValue::Boolean(true))
        .unwrap();
    let pending_html = render_ctx_html(&ctx);
    assert!(pending_html.contains("animate-spin"), "{pending_html}");
    assert!(pending_html.contains("aria-busy=\"true\""), "{pending_html}");

    // button-async
    let async_html = render_stage(&story("button-async"));
    assert!(async_html.contains(">Save changes<"), "{async_html}");

    // drawer-swipe-area
    let swipe_html = render_stage(&story("drawer-swipe-area"));
    assert!(swipe_html.contains("SWIPE HERE"), "{swipe_html}");
    assert!(!swipe_html.contains("Open Drawer"), "{swipe_html}");
    assert!(swipe_html.contains("data-swipe-direction"), "{swipe_html}");

    // drawer-detached
    let detached_html = render_stage(&story("drawer-detached"));
    assert!(detached_html.contains("Invite teammates"), "{detached_html}");
    assert!(detached_html.contains("Billing summary"), "{detached_html}");

    // drawer-indent / drawer-non-modal / drawer-virtual-keyboard
    let indent_html = render_stage(&story("drawer-indent"));
    assert!(indent_html.contains("Open Drawer"), "{indent_html}");
    let non_modal_html = render_stage(&story("drawer-non-modal"));
    assert!(non_modal_html.contains("Background clicks: 0"), "{non_modal_html}");
    let vkb_html = render_stage(&story("drawer-virtual-keyboard"));
    assert!(vkb_html.contains("Open keyboard-aware drawer"), "{vkb_html}");

    // select default + grouped + multiple + object-values
    let select_html = render_stage(&story("select"));
    assert!(
        monoxus_site::stories::select_story::ITEM_CLASS
            .contains("data-[highlighted]:bg-muted")
    );
    assert!(
        select_html.contains("aria-[invalid=true]:border-destructive"),
        "{select_html}"
    );
    assert!(select_html.contains("Apple"), "{select_html}");
    assert!(select_html.contains("Select apple"), "{select_html}");
    assert!(
        select_html.contains("data-placeholder=\"true\""),
        "{select_html}"
    );

    let grouped_html = render_stage(&story("select-grouped"));
    assert!(grouped_html.contains("Produce"), "{grouped_html}");
    assert!(grouped_html.contains("Select produce"), "{grouped_html}");

    let multi_html = render_stage(&story("select-multiple"));
    assert!(multi_html.contains("Languages"), "{multi_html}");
    assert!(multi_html.contains("JavaScript (+1 more)"), "{multi_html}");

    let obj_html = render_stage(&story("select-object-values"));
    assert!(obj_html.contains("Shipping method"), "{obj_html}");
    assert!(
        obj_html.contains("Delivers in 4-6 business days ($4.99)"),
        "{obj_html}"
    );
}
