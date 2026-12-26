use monoxus_site::stories::all_stories;
use storybooxus::StoryContext;

use crate::story;
use super::scanner::collect_rs_files;

// ---------------------------------------------------------------------------
// 8. Guards 5–7: Grouped Imports, Preserved `for` Loops & Brand-Free Copy
// ---------------------------------------------------------------------------

fn use_line_prefix(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let rest = trimmed.strip_prefix("use ")?.trim_end_matches(';').trim();
    let idx = rest.rfind("::")?;
    Some(&rest[..idx])
}

#[test]
fn guard5_no_duplicate_prefix_imports_in_story_sources_and_codegen() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect_rs_files(
        &manifest_dir.join("src").join("stories"),
        Some("snippets"),
        &mut files,
    );
    files.sort();

    let mut violations = Vec::new();

    // 1. Scan `imports: [ ... ]` blocks in story sources.
    for path in &files {
        let rel = path
            .strip_prefix(manifest_dir)
            .unwrap_or(path)
            .display()
            .to_string();
        let src = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let mut cursor = 0usize;
        while let Some(pos) = src[cursor..].find("imports:") {
            let start = cursor + pos + "imports:".len();
            let Some(open_rel) = src[start..].find('[') else {
                break;
            };
            let open_idx = start + open_rel + 1;
            let Some(close_rel) = src[open_idx..].find(']') else {
                break;
            };
            let block = &src[open_idx..open_idx + close_rel];
            let mut seen = std::collections::HashSet::new();
            for line in block.lines() {
                let trimmed = line.trim().trim_end_matches(',').trim();
                if let Some(inner) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
                    && let Some(prefix) = use_line_prefix(inner)
                    && !seen.insert(prefix.to_string())
                {
                    violations.push(format!(
                        "{rel}: duplicate-prefix import `{prefix}::*` in imports: [...]"
                    ));
                }
            }
            cursor = open_idx + close_rel + 1;
        }
    }

    // 2. Scan rendered Headless and Styled snippets for every registered story.
    for entry in all_stories() {
        let slug = entry.meta().slug;
        let ctx = StoryContext::headless(entry.instantiate());
        for (mode, code) in [
            ("headless", ctx.render_codegen(None, false)),
            ("styled", ctx.render_styled_codegen(None, false)),
        ] {
            let mut seen = std::collections::HashSet::new();
            for line in code.lines() {
                if let Some(prefix) = use_line_prefix(line)
                    && !seen.insert(prefix.to_string())
                {
                    violations.push(format!(
                        "{slug} ({mode}): duplicate-prefix import `{prefix}::*` in codegen"
                    ));
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Guard 5 duplicate-prefix import violations ({}):\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn guard6_preserved_for_loops_and_self_contained_iterators() {
    let loop_stories: &[(&str, Option<&str>)] = &[
        ("select", Some("const APPLES:")),
        ("select-grouped", Some("const FRUITS:")),
        ("select-multiple", Some("const LANGUAGES:")),
        ("select-object-values", Some("const METHODS:")),
        ("combobox", Some("const FRUITS:")),
        ("combobox-create-items", Some("const FRUITS:")),
        ("combobox-grouped", Some("const PRODUCE_FRUITS:")),
        ("combobox-multiple", Some("const LANGUAGES:")),
        ("scroll-area-both", None),
        ("dialog-outside-scroll", Some("const SECTIONS:")),
        ("dialog-inside-scroll", Some("const SECTIONS:")),
        ("drawer-virtual-keyboard", Some("const FIELDS:")),
        ("navigation-menu", Some("const OVERVIEW_LINKS:")),
        ("navigation-menu-nested", Some("const OVERVIEW_LINKS:")),
        ("navigation-menu-nested-inline", Some("const AUDIENCE_MENUS:")),
        ("otp-field", Some("const OTP_LENGTH:")),
        ("otp-field-alphanumeric", Some("const OTP_LENGTH:")),
        ("otp-field-grouped", Some("const OTP_LENGTH:")),
        ("otp-field-custom-sanitize", Some("const OTP_LENGTH:")),
        ("otp-field-password", Some("const OTP_LENGTH:")),
        ("slider-marks", Some("const MARKS:")),
        ("carousel", Some("const SLIDES:")),
        ("carousel-vertical", Some("const VERTICAL_SLIDES:")),
        ("carousel-autoplay", Some("const AUTOPLAY_SLIDES:")),
        ("command", Some("const SUGGESTIONS:")),
        ("command-dialog", Some("const DIALOG_ITEMS:")),
    ];

    for &(slug, expected_preamble) in loop_stories {
        let entry = story(slug);
        let ctx = StoryContext::headless(entry.instantiate());
        for (mode, code) in [
            ("headless", ctx.render_codegen(None, false)),
            ("styled", ctx.render_styled_codegen(None, false)),
        ] {
            let rsx_pos = code
                .find("rsx! {")
                .unwrap_or_else(|| panic!("{slug} ({mode}): missing `rsx! {{` in:\n{code}"));
            let (before_rsx, rsx_body) = code.split_at(rsx_pos);
            assert!(
                rsx_body.contains("for ") && rsx_body.contains(" in "),
                "{slug} ({mode}): expected preserved `for ... in ...` loop in rsx! body:\n{code}"
            );
            if let Some(preamble_decl) = expected_preamble {
                assert!(
                    before_rsx.contains(preamble_decl),
                    "{slug} ({mode}): expected self-contained `{preamble_decl}` in preamble:\n{code}"
                );
            }
        }
    }
}

#[test]
fn guard7_no_external_brand_copy_in_stories() {
    const FORBIDDEN: &[&str] = &["base ui", "base-ui", "bits ui", "bits-ui", "radix"];

    let mut violations = Vec::new();
    let check_text = |where_: &str, text: &str, out: &mut Vec<String>| {
        // Strip legitimate `--radix-*` and `data-radix-*` runtime identifiers before scanning.
        let sanitized = text
            .to_ascii_lowercase()
            .replace("--radix-", "")
            .replace("data-radix-", "");
        for needle in FORBIDDEN {
            if sanitized.contains(needle) {
                out.push(format!("{where_}: forbidden brand token `{needle}` in `{text}`"));
            }
        }
    };

    for entry in all_stories() {
        let meta = entry.meta();
        let slug = meta.slug;
        check_text(&format!("{slug}.meta.title"), meta.title, &mut violations);
        check_text(
            &format!("{slug}.meta.description"),
            meta.description,
            &mut violations,
        );
        for spec in entry.control_specs() {
            check_text(
                &format!("{slug}.control.{}.label", spec.key),
                &spec.label,
                &mut violations,
            );
            check_text(
                &format!("{slug}.control.{}.default", spec.key),
                &format!("{:?}", spec.default_value),
                &mut violations,
            );
        }
        let ctx = StoryContext::headless(entry.instantiate());
        check_text(
            &format!("{slug}.codegen.headless"),
            &ctx.render_codegen(None, false),
            &mut violations,
        );
        check_text(
            &format!("{slug}.codegen.styled"),
            &ctx.render_styled_codegen(None, false),
            &mut violations,
        );
    }

    assert!(
        violations.is_empty(),
        "Guard 7 external brand copy violations ({}):\n{}",
        violations.len(),
        violations.join("\n")
    );
}

// ---------------------------------------------------------------------------
// Guard 13: No `monoxus::foundation::*` in Story `imports: [...]`, Snippets,
// or Rendered Headless/Styled Codegen
// ---------------------------------------------------------------------------

#[test]
fn guard13_no_foundation_imports_in_user_facing_story_snippets_and_codegen() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut violations = Vec::new();

    // 1. Scan `imports: [ ... ]` blocks in story sources (top-of-file Rust `use`
    // statements used purely by stage helpers are intentionally untouched).
    let mut story_files = Vec::new();
    collect_rs_files(
        &manifest_dir.join("src").join("stories"),
        Some("snippets"),
        &mut story_files,
    );
    story_files.sort();
    for path in &story_files {
        let rel = path
            .strip_prefix(manifest_dir)
            .unwrap_or(path)
            .display()
            .to_string();
        let src = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let mut cursor = 0usize;
        while let Some(pos) = src[cursor..].find("imports:") {
            let start = cursor + pos + "imports:".len();
            let Some(open_rel) = src[start..].find('[') else {
                break;
            };
            let open_idx = start + open_rel + 1;
            let Some(close_rel) = src[open_idx..].find(']') else {
                break;
            };
            let block = &src[open_idx..open_idx + close_rel];
            for line in block.lines() {
                if line.contains("monoxus::foundation::") {
                    violations.push(format!(
                        "{rel}: forbidden `monoxus::foundation::` in imports: [...] -> {}",
                        line.trim()
                    ));
                }
            }
            cursor = open_idx + close_rel + 1;
        }
    }

    // 2. Scan canonical snippet files (`src/stories/snippets/*.rs`).
    let mut snippet_files = Vec::new();
    collect_rs_files(
        &manifest_dir.join("src").join("stories").join("snippets"),
        None,
        &mut snippet_files,
    );
    snippet_files.sort();
    for path in &snippet_files {
        let rel = path
            .strip_prefix(manifest_dir)
            .unwrap_or(path)
            .display()
            .to_string();
        let src = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        for (idx, line) in src.lines().enumerate() {
            if !line.trim().starts_with("//") && line.contains("monoxus::foundation::") {
                violations.push(format!(
                    "{rel}:{}: forbidden `monoxus::foundation::` in snippet",
                    idx + 1
                ));
            }
        }
    }

    // 3. Scan rendered Headless and Styled codegen for every registered story.
    for entry in all_stories() {
        let slug = entry.meta().slug;
        let ctx = StoryContext::headless(entry.instantiate());
        for (mode, code) in [
            ("headless", ctx.render_codegen(None, false)),
            ("styled", ctx.render_styled_codegen(None, false)),
        ] {
            if code.contains("monoxus::foundation::") {
                violations.push(format!(
                    "{slug} ({mode} codegen): forbidden `monoxus::foundation::` reference"
                ));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Guard 13 `monoxus::foundation::` violations ({}):\n{}",
        violations.len(),
        violations.join("\n")
    );
}
