// ---------------------------------------------------------------------------
// 3. Pure Headless RSX & Two-Arm `rustc`-Compiled `golden!` Checks (14 Stories)
// ---------------------------------------------------------------------------

macro_rules! golden {
    ($($body:tt)*) => {{
        let _compiled: fn() -> Element = || rsx! { $($body)* };
        stringify!($($body)*)
    }};
}

mod alert_dialog;
mod calendars;
mod carousel_pagination;
mod checks;
mod command;
mod date_pickers;
mod datetime_fields;
mod dialog;
mod disclosure_action;
mod display_status;
mod drawer;
mod feedback_tooltip;
mod floating;
mod forms;
mod inputs_layout;
mod menus;
mod navigation_menu;
mod otp_field;
mod rating_resizable;
mod slider;
mod toggles;

use monoxus_site::stories::all_stories;
use storybooxus::StoryContext;
use storybooxus::storycore::ControlValue;

use crate::story;

fn squash(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn body_of(generated: &str) -> String {
    let start = generated.find("rsx! {").expect("rsx! block") + "rsx! {".len();
    let end = generated.rfind('}').expect("closing brace");
    squash(&generated[start..end])
}

fn preamble_of(generated: &str) -> String {
    let rsx_pos = generated.find("rsx! {").expect("rsx! block");
    let before = &generated[..rsx_pos];
    let lines: Vec<&str> = before
        .lines()
        .filter(|l| {
            let t = l.trim();
            !t.is_empty() && !t.starts_with("use ")
        })
        .collect();
    squash(&lines.join("\n"))
}

fn render_code_with_controls(
    slug: &str,
    controls: &[(&str, ControlValue)],
    include_defaults: bool,
) -> String {
    let ctx = StoryContext::headless(story(slug).instantiate());
    for (k, v) in controls {
        ctx.set_control(k, v.clone())
            .unwrap_or_else(|e| panic!("failed setting control {k} on {slug}: {e}"));
    }
    ctx.render_codegen(None, include_defaults)
}

#[test]
fn all_stories_emit_pure_headless_rsx_and_resolved_styled_codegen() {
    for s in all_stories() {
        let ctx = StoryContext::headless(s.instantiate());
        for include_defaults in [false, true] {
            let code = ctx.render_codegen(None, include_defaults);
            assert!(
                !code.contains("class:"),
                "story {} (include_defaults={include_defaults}) leaked class: prop:\n{code}",
                s.slug()
            );
            assert!(
                !code.contains("style:"),
                "story {} (include_defaults={include_defaults}) leaked style: prop:\n{code}",
                s.slug()
            );
            assert!(
                !code.contains("key:"),
                "story {} (include_defaults={include_defaults}) leaked key: prop:\n{code}",
                s.slug()
            );
            assert!(
                !code.contains("use_stable_id"),
                "story {} leaked use_stable_id in headless codegen:\n{code}",
                s.slug()
            );
            assert!(
                code.contains("rsx! {"),
                "story {} missing rsx! block:\n{code}",
                s.slug()
            );
        }

        let styled = ctx.render_styled_codegen(None, false);
        assert!(
            styled.contains("class: \""),
            "story {} styled codegen missing resolved class: literal:\n{styled}",
            s.slug()
        );
        assert!(
            !styled.contains("STAGE_CLASS"),
            "story {} styled codegen leaked STAGE_CLASS:\n{styled}",
            s.slug()
        );
        assert!(
            !styled.contains("key:"),
            "story {} styled codegen leaked key: prop:\n{styled}",
            s.slug()
        );
        assert!(
            !styled.contains("use_stable_id"),
            "story {} styled codegen leaked use_stable_id:\n{styled}",
            s.slug()
        );
        for raw_const in [
            "BUTTON_CLASS",
            "LINK_BUTTON_CLASS",
            "TRIGGER_CLASS",
            "CONTENT_CLASS",
            "NESTED_POPUP_CLASS",
            "SNAP_POPUP_CLASS",
            "VKB_POPUP_CLASS",
        ] {
            assert!(
                !styled.contains(raw_const),
                "story {} styled codegen leaked raw const `{raw_const}`:\n{styled}",
                s.slug()
            );
        }
    }

    // Verify Drawer styled codegen resolves Base UI CSS variable bindings.
    let drawer_styled =
        StoryContext::headless(story("drawer").instantiate()).render_styled_codegen(None, false);
    assert!(drawer_styled.contains("--drawer-swipe-movement-y"), "{drawer_styled}");
    assert!(drawer_styled.contains("--drawer-swipe-progress"), "{drawer_styled}");

    let indent_styled = StoryContext::headless(story("drawer-indent").instantiate())
        .render_styled_codegen(None, false);
    assert!(indent_styled.contains("--drawer-swipe-progress"), "{indent_styled}");
    assert!(indent_styled.contains("drawer-indent-stage"), "{indent_styled}");

    let nested_styled = StoryContext::headless(story("drawer-nested").instantiate())
        .render_styled_codegen(None, false);
    assert!(nested_styled.contains("--nested-drawers"), "{nested_styled}");
    assert!(nested_styled.contains("--drawer-height"), "{nested_styled}");
    assert!(nested_styled.contains("--drawer-frontmost-height"), "{nested_styled}");
    assert!(nested_styled.contains("--drawer-swipe-movement-y"), "{nested_styled}");

    let non_modal_styled = StoryContext::headless(story("drawer-non-modal").instantiate())
        .render_styled_codegen(None, false);
    assert!(non_modal_styled.contains("--drawer-swipe-movement-x"), "{non_modal_styled}");

    let snap_styled = StoryContext::headless(story("drawer-snap-points").instantiate())
        .render_styled_codegen(None, false);
    assert!(snap_styled.contains("--drawer-snap-point-offset"), "{snap_styled}");
    assert!(snap_styled.contains("--drawer-swipe-movement-y"), "{snap_styled}");

    let swipe_styled = StoryContext::headless(story("drawer-swipe-area").instantiate())
        .render_styled_codegen(None, false);
    assert!(swipe_styled.contains("--drawer-swipe-movement-x"), "{swipe_styled}");
    assert!(swipe_styled.contains("drawer-swipe-area-stage"), "{swipe_styled}");

    let vkb_styled = StoryContext::headless(story("drawer-virtual-keyboard").instantiate())
        .render_styled_codegen(None, false);
    assert!(vkb_styled.contains("--drawer-keyboard-inset"), "{vkb_styled}");
    assert!(vkb_styled.contains("--drawer-swipe-movement-y"), "{vkb_styled}");
}
