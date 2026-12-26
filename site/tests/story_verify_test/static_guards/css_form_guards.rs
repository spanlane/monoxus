use super::scanner::{
    block_contains_control_element, block_has_top_level_prop, collect_rs_files,
    extract_rsx_blocks, extract_string_literals,
};

fn check_tailwind_translate_transform_split(path_label: &str, src: &str) -> Vec<String> {
    let mut violations = Vec::new();
    for (line, lit) in extract_string_literals(src) {
        let mut has_translate_xy = false;
        let mut has_starting_ending_translate = false;
        let mut has_arbitrary_transform = false;
        let mut has_transition_transform_without_translate = false;

        for token in lit.split_whitespace() {
            if token.contains("translate-x-") || token.contains("translate-y-") {
                has_translate_xy = true;
            }
            if (token.contains("data-[starting-style]:") || token.contains("data-[ending-style]:"))
                && token.contains("translate-")
            {
                has_starting_ending_translate = true;
            }
            if token.contains("[transform:") {
                has_arbitrary_transform = true;
            }
            if let Some(idx) = token.find("transition-[") {
                let rest = &token[idx + "transition-[".len()..];
                if let Some(end) = rest.find(']') {
                    let list = &rest[..end];
                    let has_transform = list.split(',').any(|item| item.trim() == "transform");
                    let has_translate = list.split(',').any(|item| item.trim() == "translate");
                    if has_transform && !has_translate {
                        has_transition_transform_without_translate = true;
                    }
                }
            }
        }

        if (has_translate_xy || has_starting_ending_translate)
            && (has_arbitrary_transform || has_transition_transform_without_translate)
        {
            violations.push(format!(
                "{path_label}:{line}: Tailwind v4 translate/transform split anti-pattern in class literal: {lit:?}"
            ));
        }
    }
    violations
}

/// Guard 2: Non-transitioned press-scale (`active:scale-` paired with `transition-colors`).
fn check_non_transitioned_press_scale(path_label: &str, src: &str) -> Vec<String> {
    let mut violations = Vec::new();
    for (line, lit) in extract_string_literals(src) {
        let mut has_active_scale = false;
        let mut has_transition_colors = false;
        for token in lit.split_whitespace() {
            if token.starts_with("active:scale-") || token.contains(":active:scale-") {
                has_active_scale = true;
            }
            if token == "transition-colors" || token.ends_with(":transition-colors") {
                has_transition_colors = true;
            }
        }
        if has_active_scale && has_transition_colors {
            violations.push(format!(
                "{path_label}:{line}: non-transitioned press-scale (`active:scale-` with `transition-colors`): {lit:?}"
            ));
        }
    }
    violations
}

/// Guard 3: Uncontrolled static `value:` on raw `input {` or `textarea {`.
fn check_uncontrolled_static_value(path_label: &str, src: &str) -> Vec<String> {
    let mut violations = Vec::new();
    for tag in ["input", "textarea"] {
        for (line, body) in extract_rsx_blocks(src, tag) {
            let has_value = block_has_top_level_prop(&body, "value");
            let has_guard = block_has_top_level_prop(&body, "oninput")
                || block_has_top_level_prop(&body, "readonly")
                || block_has_top_level_prop(&body, "disabled");
            if has_value && !has_guard {
                violations.push(format!(
                    "{path_label}:{line}: uncontrolled raw `{tag} {{` sets `value:` without `oninput`, `readonly`, or `disabled` (use `initial_value:` instead)"
                ));
            }
        }
    }
    violations
}

/// Guard 4: Raw HTML `label {` association (`r#for:` or wrapped control).
fn check_raw_label_association(path_label: &str, src: &str) -> Vec<String> {
    const WRAPPED_CONTROLS: &[&str] = &[
        "input",
        "textarea",
        "select",
        "Switch",
        "Checkbox",
        "RadioGroup::Item",
        "Slider",
    ];
    let mut violations = Vec::new();
    for (line, body) in extract_rsx_blocks(src, "label") {
        let has_for = block_has_top_level_prop(&body, "r#for");
        let has_wrapped = WRAPPED_CONTROLS
            .iter()
            .any(|ctrl| block_contains_control_element(&body, ctrl));
        if !has_for && !has_wrapped {
            violations.push(format!(
                "{path_label}:{line}: raw `label {{` lacks `r#for:` and wraps no control ({WRAPPED_CONTROLS:?})"
            ));
        }
    }
    violations
}

/// Guard 8: `cursor-not-allowed` without an explicit disabled-state modifier prefix.
fn check_unqualified_cursor_not_allowed(path_label: &str, src: &str) -> Vec<String> {
    const DISABLED_PREFIXES: &[&str] = &[
        "disabled:",
        "data-[disabled]:",
        "data-[disabled=true]:",
        "aria-disabled:",
        "aria-[disabled=true]:",
        "[&:disabled]:",
        "group-disabled:",
        "group-data-[disabled]:",
        "peer-disabled:",
        "peer-data-[disabled]:",
    ];
    let mut violations = Vec::new();
    for (line, lit) in extract_string_literals(src) {
        for token in lit.split_whitespace() {
            let prefix = if token == "cursor-not-allowed" {
                ""
            } else if let Some(p) = token.strip_suffix(":cursor-not-allowed") {
                p
            } else {
                continue;
            };
            let prefix_with_colon = if prefix.is_empty() {
                String::new()
            } else {
                format!("{prefix}:")
            };
            let has_disabled_modifier = DISABLED_PREFIXES.iter().any(|m| {
                prefix_with_colon.starts_with(m)
                    || prefix_with_colon.contains(&format!(":{m}"))
            });
            if !has_disabled_modifier {
                violations.push(format!(
                    "{path_label}:{line}: `cursor-not-allowed` token `{token}` lacks a disabled-state modifier prefix (e.g. `disabled:` or `data-[disabled]:`)"
                ));
            }
        }
    }
    violations
}

#[test]
fn static_css_and_form_anti_pattern_guards() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect_rs_files(
        &manifest_dir.join("src").join("stories"),
        Some("snippets"),
        &mut files,
    );
    files.sort();
    assert!(!files.is_empty(), "expected story .rs files to scan");

    let mut violations = Vec::new();
    for path in &files {
        let rel = path
            .strip_prefix(manifest_dir)
            .unwrap_or(path)
            .display()
            .to_string();
        let src = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        violations.extend(check_tailwind_translate_transform_split(&rel, &src));
        violations.extend(check_non_transitioned_press_scale(&rel, &src));
        violations.extend(check_uncontrolled_static_value(&rel, &src));
        violations.extend(check_raw_label_association(&rel, &src));
        violations.extend(check_unqualified_cursor_not_allowed(&rel, &src));
    }

    assert!(
        violations.is_empty(),
        "static CSS/form anti-pattern guard violations ({}):\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn static_css_and_form_guard_self_tests() {
    // Guard 1: Tailwind v4 translate-[xy]- split
    assert!(
        !check_tailwind_translate_transform_split(
            "synth.rs",
            r#"const C: &str = "translate-y-4 [transform:translateY(var(--y))]";"#
        )
        .is_empty()
    );
    assert!(
        !check_tailwind_translate_transform_split(
            "synth.rs",
            r#"const C: &str = "translate-x-2 transition-[transform,opacity] duration-200";"#
        )
        .is_empty()
    );
    assert!(
        !check_tailwind_translate_transform_split(
            "synth.rs",
            r#"const C: &str = "data-[starting-style]:translate-y-full [transform:translateY(0)]";"#
        )
        .is_empty()
    );
    assert!(
        !check_tailwind_translate_transform_split(
            "synth.rs",
            r#"const C: &str = "data-[ending-style]:-translate-x-4 transition-[transform]";"#
        )
        .is_empty()
    );
    // Valid static centering with transition-[scale,opacity]
    assert!(
        check_tailwind_translate_transform_split(
            "valid.rs",
            r#"const C: &str = "fixed left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 transition-[scale,opacity]";"#
        )
        .is_empty()
    );
    // Valid Tailwind v4 transition-transform (which transitions translate)
    assert!(
        check_tailwind_translate_transform_split(
            "valid.rs",
            r#"const C: &str = "translate-x-0 data-[state=checked]:translate-x-4 transition-transform";"#
        )
        .is_empty()
    );
    // Valid explicit transition-[transform,translate,opacity]
    assert!(
        check_tailwind_translate_transform_split(
            "valid.rs",
            r#"const C: &str = "translate-y-2 transition-[transform,translate,opacity]";"#
        )
        .is_empty()
    );

    // Guard 2: Non-transitioned press-scale
    assert!(
        !check_non_transitioned_press_scale(
            "synth.rs",
            r#"const C: &str = "bg-dark transition-colors hover:bg-dark/90 active:scale-[0.98]";"#
        )
        .is_empty()
    );
    assert!(
        check_non_transitioned_press_scale(
            "valid.rs",
            r#"const C: &str = "bg-dark transition-colors hover:bg-dark/90 active:bg-dark/80";"#
        )
        .is_empty()
    );
    assert!(
        check_non_transitioned_press_scale(
            "valid.rs",
            r#"const C: &str = "bg-dark transition-transform active:scale-[0.98]";"#
        )
        .is_empty()
    );

    // Guard 3: Uncontrolled static `value:` on raw input / textarea
    assert!(
        !check_uncontrolled_static_value(
            "synth.rs",
            r#"rsx! { input { id: "w", r#type: "text", value: "320px" } }"#
        )
        .is_empty()
    );
    assert!(
        !check_uncontrolled_static_value(
            "synth.rs",
            r#"rsx! { textarea { id: "bio", value: "hello" } }"#
        )
        .is_empty()
    );
    assert!(
        check_uncontrolled_static_value(
            "valid.rs",
            r#"rsx! { input { id: "w", r#type: "text", initial_value: "320px" } }"#
        )
        .is_empty()
    );
    assert!(
        check_uncontrolled_static_value(
            "valid.rs",
            r#"rsx! { input { value: "{val}", oninput: move |e| val.set(e.value()) } }"#
        )
        .is_empty()
    );
    assert!(
        check_uncontrolled_static_value(
            "valid.rs",
            r#"rsx! { textarea { value: "fixed", readonly: true } }"#
        )
        .is_empty()
    );
    assert!(
        check_uncontrolled_static_value(
            "valid.rs",
            r#"rsx! { input { value: "locked", disabled: true } }"#
        )
        .is_empty()
    );

    // Guard 4: Raw HTML `label {` association
    assert!(
        !check_raw_label_association(
            "synth.rs",
            r#"rsx! { label { class: "text-xs", "Unassociated label" } }"#
        )
        .is_empty()
    );
    assert!(
        check_raw_label_association(
            "valid.rs",
            r#"rsx! { label { r#for: "api-key", "API Key" } }"#
        )
        .is_empty()
    );
    assert!(
        check_raw_label_association(
            "valid.rs",
            r#"rsx! { label { class: "flex items-center gap-2", Switch { default_checked: true } span { "Notifications" } } }"#
        )
        .is_empty()
    );
    assert!(
        check_raw_label_association(
            "valid.rs",
            r#"rsx! { label { RadioGroup::Item { value: "a" } "Option A" } }"#
        )
        .is_empty()
    );

    // Guard 8: Unqualified `cursor-not-allowed` without a disabled-state modifier prefix
    assert!(
        !check_unqualified_cursor_not_allowed(
            "synth.rs",
            r#"const C: &str = "inline-flex cursor-not-allowed";"#
        )
        .is_empty()
    );
    assert!(
        !check_unqualified_cursor_not_allowed(
            "synth.rs",
            r#"const C: &str = "data-[disabled]:opacity-50 data-[focusable]:cursor-not-allowed";"#
        )
        .is_empty()
    );
    assert!(
        !check_unqualified_cursor_not_allowed(
            "synth.rs",
            r#"const C: &str = "hover:cursor-not-allowed";"#
        )
        .is_empty()
    );
    assert!(
        check_unqualified_cursor_not_allowed(
            "valid.rs",
            r#"const C: &str = "disabled:cursor-not-allowed data-[disabled]:data-[focusable]:cursor-not-allowed aria-disabled:cursor-not-allowed [&:disabled]:cursor-not-allowed group-disabled:cursor-not-allowed group-data-[disabled]:cursor-not-allowed peer-disabled:cursor-not-allowed peer-data-[disabled]:cursor-not-allowed";"#
        )
        .is_empty()
    );
}
