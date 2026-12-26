use std::path::PathBuf;

use super::scanner::{collect_rs_files, extract_story_rsx_blocks};

const CASCADING_STATE_PROPS: &[&str] = &["required", "disabled", "read_only", "invalid"];
const ALLOW_ANNOTATION: &str = "// [ALLOW-INDEPENDENT-STATE-PROP]";

fn line_binds_state_prop(trimmed_code: &str, prop: &str) -> bool {
    let Some(rest) = trimmed_code.strip_prefix(prop) else {
        return false;
    };
    let Some(rhs) = rest.strip_prefix(':') else {
        return false;
    };
    let rhs = rhs.trim_start();
    rhs.starts_with("state.") || rhs.starts_with("!state.")
}

fn line_hardcodes_true_prop(trimmed_code: &str, prop: &str) -> bool {
    let Some(rest) = trimmed_code.strip_prefix(prop) else {
        return false;
    };
    let Some(rhs) = rest.strip_prefix(':') else {
        return false;
    };
    let rhs = rhs.trim();
    rhs == "true," || rhs == "true" || rhs == "Some(true)," || rhs == "Some(true)"
}

fn check_control_shadowing(path_label: &str, src: &str) -> Vec<String> {
    let mut violations = Vec::new();
    for (block_start_line, body) in extract_story_rsx_blocks(src) {
        let lines: Vec<(usize, &str)> = body
            .lines()
            .enumerate()
            .map(|(offset, l)| (block_start_line + offset, l))
            .collect();

        for &prop in CASCADING_STATE_PROPS {
            let has_state_binding = lines.iter().any(|(_, raw)| {
                let code = raw.split("//").next().unwrap_or("").trim();
                line_binds_state_prop(code, prop)
            });
            if !has_state_binding {
                continue;
            }

            for &(line_no, raw) in &lines {
                if raw.contains(ALLOW_ANNOTATION) {
                    continue;
                }
                let code = raw.split("//").next().unwrap_or("").trim();
                if line_hardcodes_true_prop(code, prop) {
                    violations.push(format!(
                        "{path_label}:{line_no}: hardcoded `{code}` shadows cascading `{prop}: state.*` control in the same story_rsx! block"
                    ));
                }
            }
        }
    }
    violations
}

#[test]
fn guard9_no_hardcoded_true_shadowing_cascading_state_controls() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let stories_dir = manifest_dir.join("src/stories");
    let mut files = Vec::new();
    collect_rs_files(&stories_dir, Some("snippets"), &mut files);
    files.sort();
    assert!(!files.is_empty(), "expected story files under src/stories/");

    let mut violations = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(&manifest_dir)
            .unwrap_or(&path)
            .display()
            .to_string();
        let src = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed reading {rel}: {e}"));
        violations.extend(check_control_shadowing(&rel, &src));
    }

    assert!(
        violations.is_empty(),
        "Guard 9 cascading control-shadowing violations ({}):\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn guard9_self_tests() {
    let bad = r#"
        story_rsx! {
            state: |state: &S, _ctx|
            rsx: {
                Field {
                    required: state.required,
                    Field::Control {
                        required: true,
                    }
                }
            }
        }
    "#;
    assert_eq!(check_control_shadowing("test.rs", bad).len(), 1);

    let allowed = r#"
        story_rsx! {
            state: |state: &S, _ctx|
            rsx: {
                Field {
                    disabled: state.disabled,
                    Select::Item {
                        disabled: true, // [ALLOW-INDEPENDENT-STATE-PROP]
                    }
                }
            }
        }
    "#;
    assert!(check_control_shadowing("test.rs", allowed).is_empty());

    let clean = r#"
        story_rsx! {
            state: |state: &S, _ctx|
            rsx: {
                Field {
                    required: state.required,
                    Field::Control {}
                }
            }
        }
    "#;
    assert!(check_control_shadowing("test.rs", clean).is_empty());
}
