use super::scanner::{collect_rs_files, extract_string_literals};

// ---------------------------------------------------------------------------
// Guard 11: Orientation-Layout Adaptation Guard
// ---------------------------------------------------------------------------

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Returns `true` if `src` defines a `#[derive(... StoryControls ...)]` struct
/// declaring a `pub orientation:` control field.
fn has_orientation_story_control(src: &str) -> bool {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        let Some(rel_derive) = src[i..].find("#[derive(") else {
            break;
        };
        let derive_start = i + rel_derive;
        let Some(rel_end) = src[derive_start..].find(")]") else {
            break;
        };
        let derive_end = derive_start + rel_end + 2;
        let derive_attr = &src[derive_start..derive_end];
        if !derive_attr.contains("StoryControls") {
            i = derive_end;
            continue;
        }

        // Locate the struct body following this derive attribute.
        let after_derive = &src[derive_end..];
        let Some(rel_struct) = after_derive.find("struct ") else {
            i = derive_end;
            continue;
        };
        let struct_start = derive_end + rel_struct;
        let Some(rel_brace) = src[struct_start..].find('{') else {
            i = struct_start + 6;
            continue;
        };
        let body_start = struct_start + rel_brace + 1;
        let mut k = body_start;
        let mut depth = 1usize;
        while k < len && depth > 0 {
            match bytes[k] {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
            k += 1;
        }
        let body = &src[body_start..k.saturating_sub(1)];
        for line in body.lines() {
            let code = line.split("//").next().unwrap_or("").trim();
            if let Some(rest) = code.strip_prefix("pub orientation") {
                let trimmed = rest.trim_start();
                if trimmed.starts_with(':') {
                    return true;
                }
            }
        }
        i = k;
    }

    false
}

/// Returns `true` if `src` contains a `setup: { ... }` block referencing
/// `state.orientation` (outside comments) for adaptive layout/class branching.
fn has_setup_orientation_branching(src: &str) -> bool {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        let Some(rel_setup) = src[i..].find("setup:") else {
            break;
        };
        let pos = i + rel_setup;
        let before_ok = pos == 0 || !is_ident_char(bytes[pos - 1]);
        if !before_ok {
            i = pos + 6;
            continue;
        }
        let mut j = pos + 6;
        while j < len && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j < len && bytes[j] == b'{' {
            let body_start = j + 1;
            let mut k = body_start;
            let mut depth = 1usize;
            while k < len && depth > 0 {
                match bytes[k] {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => {}
                }
                k += 1;
            }
            let body = &src[body_start..k.saturating_sub(1)];
            for line in body.lines() {
                let code = line.split("//").next().unwrap_or("");
                if code.contains("state.orientation") {
                    return true;
                }
            }
            i = k;
        } else {
            i = pos + 6;
        }
    }

    false
}

/// Checks whether a story file with an `orientation` control adapts container
/// or part layout via `data-[orientation=...]` selectors or `setup:` branching.
fn check_orientation_layout_adaptation(rel_path: &str, src: &str) -> Option<String> {
    if !has_orientation_story_control(src) {
        return None;
    }

    let has_data_orientation_css = extract_string_literals(src)
        .into_iter()
        .any(|(_, lit)| lit.contains("data-[orientation="));

    if has_data_orientation_css || has_setup_orientation_branching(src) {
        return None;
    }

    Some(format!(
        "{rel_path}: declares an `orientation` StoryControls field without orientation-responsive layout styling (`data-[orientation=...]` class utilities or `setup:` `state.orientation` class branching)"
    ))
}

#[test]
fn guard11_orientation_controls_adapt_layout() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut story_files = Vec::new();
    collect_rs_files(
        &manifest_dir.join("src").join("stories"),
        Some("snippets"),
        &mut story_files,
    );
    story_files.sort();

    let mut checked_count = 0usize;
    let mut violations = Vec::new();
    for path in &story_files {
        let rel = path
            .strip_prefix(manifest_dir)
            .unwrap_or(path)
            .display()
            .to_string();
        let src = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        if has_orientation_story_control(&src) {
            checked_count += 1;
            if let Some(violation) = check_orientation_layout_adaptation(&rel, &src) {
                violations.push(violation);
            }
        }
    }

    assert!(
        checked_count >= 9,
        "expected at least 9 orientation-controlled story files, found {checked_count}"
    );
    assert!(
        violations.is_empty(),
        "Guard 11 violations ({}):\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn guard11_self_tests() {
    // Rejects a story with `pub orientation:` that only forwards `orientation: state.orientation`
    // without any `data-[orientation=` utilities or `setup:` layout branching.
    let bad_story = r#"
        #[derive(Debug, Clone, PartialEq, StoryControls)]
        pub struct BadStoryState {
            #[story(control(label = "Orientation", category = "Behavior"))]
            pub orientation: DemoOrientationChoice,
        }
        story_rsx! {
            state: |state: &BadStoryState, _ctx|
            rsx: {
                Demo {
                    orientation: state.orientation.to_orientation(),
                    class: "flex flex-col gap-2",
                }
            }
        }
    "#;
    assert!(
        check_orientation_layout_adaptation("synthetic_bad.rs", bad_story).is_some(),
        "expected Guard 11 to reject orientation control without adaptive layout"
    );

    // Accepts `data-[orientation=...]` utility styling
    let good_data_attr = r#"
        #[derive(Debug, Clone, PartialEq, StoryControls)]
        pub struct GoodDataAttrState {
            pub orientation: DemoOrientationChoice,
        }
        const ROOT: &str = "flex flex-col data-[orientation=horizontal]:flex-row";
    "#;
    assert!(
        check_orientation_layout_adaptation("synthetic_data.rs", good_data_attr).is_none(),
        "expected Guard 11 to accept `data-[orientation=...]` styling"
    );

    // Accepts `setup:` branching on `state.orientation`
    let good_setup = r#"
        #[derive(Debug, Clone, PartialEq, StoryControls)]
        pub struct GoodSetupState {
            pub orientation: DemoOrientationChoice,
        }
        story_rsx! {
            state: |state: &GoodSetupState, _ctx|
            setup: {
                let nav_class = if state.orientation == DemoOrientationChoice::Horizontal {
                    "flex flex-col"
                } else {
                    "flex flex-row"
                };
            },
            rsx: { nav { class: nav_class } }
        }
    "#;
    assert!(
        check_orientation_layout_adaptation("synthetic_setup.rs", good_setup).is_none(),
        "expected Guard 11 to accept `setup:` `state.orientation` branching"
    );

    // Ignores stories without an `orientation` control
    let no_control = r#"
        #[derive(Debug, Clone, PartialEq, StoryControls)]
        pub struct OtherState {
            pub disabled: bool,
        }
    "#;
    assert!(check_orientation_layout_adaptation("synthetic_other.rs", no_control).is_none());
}
