use monoxus_site::stories::all_stories;
use storybooxus::StoryContext;
use storybooxus::storycore::{ControlKind, ControlValue};

use super::render_ctx_html;

#[test]
fn runtime_boolean_controls_affect_rendered_output_without_shadowing() {
    let mut dead_controls = Vec::new();
    let mut shadowing_violations = Vec::new();

    for entry in all_stories() {
        let slug = entry.slug();
        let toggle_specs: Vec<_> = entry
            .control_specs()
            .iter()
            .filter(|spec| spec.kind == ControlKind::Toggle)
            .collect();

        for spec in toggle_specs {
            let ctx = StoryContext::headless(entry.instantiate());

            ctx.set_control(&spec.key, ControlValue::Boolean(false))
                .unwrap_or_else(|e| {
                    panic!("failed setting `{}`=false on `{slug}`: {e}", spec.key)
                });
            let html_false = render_ctx_html(&ctx);
            let code_false = ctx.render_codegen(None, false);

            ctx.set_control(&spec.key, ControlValue::Boolean(true))
                .unwrap_or_else(|e| {
                    panic!("failed setting `{}`=true on `{slug}`: {e}", spec.key)
                });
            let html_true = render_ctx_html(&ctx);
            let code_true = ctx.render_codegen(None, false);

            if html_false == html_true && code_false == code_true {
                dead_controls.push(format!("{slug}.{}", spec.key));
            }

            if spec.key == "required" {
                let leaked_required = html_false.contains("required=\"true\"")
                    || html_false.contains("aria-required=\"true\"")
                    || html_false.contains("data-required=\"\"");
                if leaked_required {
                    shadowing_violations.push(format!(
                        "{slug}.required=false still emitted required/aria-required/data-required in SSR HTML"
                    ));
                }
            }
        }
    }

    assert!(
        dead_controls.is_empty(),
        "No-op boolean controls detected ({}):\n{}",
        dead_controls.len(),
        dead_controls.join("\n")
    );
    assert!(
        shadowing_violations.is_empty(),
        "Cascading control-shadowing detected in SSR HTML ({}):\n{}",
        shadowing_violations.len(),
        shadowing_violations.join("\n")
    );
}
