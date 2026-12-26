use monoxus_site::stories::all_stories;
use storybooxus::StoryContext;

use super::scanner::collect_rs_files;

// ---------------------------------------------------------------------------
// Guard 10: No Unnecessary `Some(...)` Prop Wraps or `Callback::new(...)` /
// `EventHandler::new(...)` / `Button::AsyncAction::new(...)`
// ---------------------------------------------------------------------------

/// `Option<Option<T>>` controlled-nullable props where `Some(...)` is required
/// to distinguish a controlled present value from uncontrolled omission.
const ALLOWLISTED_NESTED_OPTION_PROPS: &[(&str, &str)] = &[];

const BANNED_CLOSURE_WRAPPERS: &[&str] = &[
    "Callback::new(",
    "EventHandler::new(",
    "Button::AsyncAction::new(",
];

const BANNED_VALUE_WRAPPERS: &[&str] = &[
    "Option::from(",
    "DateValue::Date(",
    "TimeValue::Time(",
];

const BANNED_STORY_SOME_GENERATORS: &[&str] = &[
    "fn rsx_some(",
    "\"Some(",
    "default = Some(",
];

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Skip a comment or string/char literal starting at `i` in `src`, returning
/// `(next_index, newlines_crossed)`.
fn skip_comment_or_literal(src: &str, i: usize) -> Option<(usize, usize)> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    if i >= len {
        return None;
    }
    if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
        let mut j = i + 2;
        while j < len && bytes[j] != b'\n' {
            j += 1;
        }
        return Some((j, 0));
    }
    if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
        let mut j = i + 2;
        let mut depth = 1usize;
        let mut nl = 0usize;
        while j < len && depth > 0 {
            if bytes[j] == b'\n' {
                nl += 1;
                j += 1;
            } else if j + 1 < len && bytes[j] == b'/' && bytes[j + 1] == b'*' {
                depth += 1;
                j += 2;
            } else if j + 1 < len && bytes[j] == b'*' && bytes[j + 1] == b'/' {
                depth -= 1;
                j += 2;
            } else {
                j += 1;
            }
        }
        return Some((j, nl));
    }
    if bytes[i] == b'r' && (i == 0 || !is_ident_char(bytes[i - 1])) {
        let mut j = i + 1;
        let mut hashes = 0usize;
        while j < len && bytes[j] == b'#' {
            hashes += 1;
            j += 1;
        }
        if j < len && bytes[j] == b'"' {
            j += 1;
            let mut nl = 0usize;
            while j < len {
                if bytes[j] == b'\n' {
                    nl += 1;
                }
                if bytes[j] == b'"' {
                    let mut k = j + 1;
                    let mut matched = 0usize;
                    while matched < hashes && k < len && bytes[k] == b'#' {
                        matched += 1;
                        k += 1;
                    }
                    if matched == hashes {
                        return Some((k, nl));
                    }
                }
                j += 1;
            }
            return Some((len, nl));
        }
    }
    if bytes[i] == b'"' {
        let mut j = i + 1;
        let mut nl = 0usize;
        while j < len {
            if bytes[j] == b'\\' && j + 1 < len {
                if bytes[j + 1] == b'\n' {
                    nl += 1;
                }
                j += 2;
                continue;
            }
            if bytes[j] == b'"' {
                return Some((j + 1, nl));
            }
            if bytes[j] == b'\n' {
                nl += 1;
            }
            j += 1;
        }
        return Some((len, nl));
    }
    if bytes[i] == b'\'' {
        if i + 2 < len && bytes[i + 1] == b'\\' {
            let mut j = i + 3;
            while j < len && bytes[j] != b'\'' && bytes[j] != b'\n' && j - i <= 10 {
                j += 1;
            }
            if j < len && bytes[j] == b'\'' {
                return Some((j + 1, 0));
            }
        } else if i + 2 < len && bytes[i + 2] == b'\'' {
            return Some((i + 3, 0));
        }
    }
    None
}

/// Extract balanced `{ ... }` bodies for every `rsx! { ... }` and `rsx: { ... }`
/// block in `src`, returning `(start_line, body_slice)`.
fn extract_rsx_macro_and_story_blocks(src: &str) -> Vec<(usize, &str)> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut out = Vec::new();

    while i < len {
        if let Some((next_i, nl)) = skip_comment_or_literal(src, i) {
            i = next_i;
            line += nl;
            continue;
        }
        if bytes[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(b"rsx") && (i == 0 || !is_ident_char(bytes[i - 1])) {
            let mut j = i + 3;
            while j < len && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < len && (bytes[j] == b'!' || bytes[j] == b':') {
                j += 1;
                while j < len && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < len && bytes[j] == b'{' {
                    let start_line = line;
                    let body_start = j + 1;
                    let mut k = body_start;
                    let mut depth = 1usize;
                    let mut inner_nl = 0usize;
                    while k < len && depth > 0 {
                        if let Some((next_k, nl)) = skip_comment_or_literal(src, k) {
                            k = next_k;
                            inner_nl += nl;
                            continue;
                        }
                        if bytes[k] == b'\n' {
                            inner_nl += 1;
                        } else if bytes[k] == b'{' {
                            depth += 1;
                        } else if bytes[k] == b'}' {
                            depth -= 1;
                            if depth == 0 {
                                out.push((start_line, &src[body_start..k]));
                                i = k + 1;
                                line += inner_nl;
                                break;
                            }
                        }
                        k += 1;
                    }
                    if depth == 0 {
                        continue;
                    }
                }
            }
        }
        i += 1;
    }

    out
}

/// Scan an RSX block body for unnecessary `<prop>: Some(...)` assignments
/// (only at `paren_depth == 0 && bracket_depth == 0`, ignoring `Some(None)`
/// and lines marked `// [ALLOW-SOME-PROP]`).
fn find_unnecessary_some_props_in_rsx(
    rel_path: &str,
    start_line: usize,
    body: &str,
) -> Vec<String> {
    let bytes = body.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut line = start_line;
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;
    let mut violations = Vec::new();

    while i < len {
        if let Some((next_i, nl)) = skip_comment_or_literal(body, i) {
            i = next_i;
            line += nl;
            continue;
        }
        match bytes[i] {
            b'\n' => {
                line += 1;
                i += 1;
                continue;
            }
            b'(' => {
                paren_depth += 1;
                i += 1;
                continue;
            }
            b')' => {
                paren_depth = paren_depth.saturating_sub(1);
                i += 1;
                continue;
            }
            b'[' => {
                bracket_depth += 1;
                i += 1;
                continue;
            }
            b']' => {
                bracket_depth = bracket_depth.saturating_sub(1);
                i += 1;
                continue;
            }
            _ => {}
        }

        if paren_depth == 0
            && bracket_depth == 0
            && (bytes[i].is_ascii_lowercase() || bytes[i] == b'_')
            && (i == 0 || !(is_ident_char(bytes[i - 1]) || bytes[i - 1] == b':'))
        {
            let ident_start = i;
            let mut j = i;
            if bytes[j..].starts_with(b"r#") {
                j += 2;
            }
            while j < len && is_ident_char(bytes[j]) {
                j += 1;
            }
            let prop_name = &body[ident_start..j];
            let mut k = j;
            while k < len && matches!(bytes[k], b' ' | b'\t') {
                k += 1;
            }
            if k < len && bytes[k] == b':' && (k + 1 >= len || bytes[k + 1] != b':') {
                let mut v = k + 1;
                while v < len && bytes[v].is_ascii_whitespace() {
                    v += 1;
                }
                if bytes[v..].starts_with(b"Some(") {
                    let after_some = body[v + "Some(".len()..].trim_start();
                    let is_some_none = after_some.starts_with("None)");
                    let line_end = body[ident_start..]
                        .find('\n')
                        .map_or(len, |off| ident_start + off);
                    let line_text = &body[ident_start..line_end];
                    let is_explicitly_allowed = line_text.contains("[ALLOW-SOME-PROP]")
                        || ALLOWLISTED_NESTED_OPTION_PROPS
                            .contains(&(rel_path, prop_name));
                    if !is_some_none && !is_explicitly_allowed {
                        violations.push(format!(
                            "{rel_path}:{line}: unnecessary `Some(...)` wrap on RSX prop `{prop_name}`"
                        ));
                    }
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }

    violations
}

/// Scan `src` for banned value wrappers (`Option::from(`, `DateValue::Date(`,
/// `TimeValue::Time(`), ignoring comments.
fn find_banned_value_wrappers(label: &str, src: &str) -> Vec<String> {
    let mut violations = Vec::new();
    for (idx, line) in src.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        for banned in BANNED_VALUE_WRAPPERS {
            if line.contains(banned) {
                violations.push(format!(
                    "{label}:{}: banned value wrapper `{banned}` (use bare value or `ChronoRange::between` instead)",
                    idx + 1
                ));
            }
        }
    }
    violations
}

/// Scan a rendered codegen RSX block for non-stage `today:` props
/// (unless explicitly annotated `// [ALLOW-PUBLIC-TODAY]`).
fn find_public_today_props_in_rsx(
    rel_path: &str,
    start_line: usize,
    body: &str,
) -> Vec<String> {
    let bytes = body.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut line = start_line;
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;
    let mut violations = Vec::new();

    while i < len {
        if let Some((next_i, nl)) = skip_comment_or_literal(body, i) {
            i = next_i;
            line += nl;
            continue;
        }
        match bytes[i] {
            b'\n' => {
                line += 1;
                i += 1;
                continue;
            }
            b'(' => {
                paren_depth += 1;
                i += 1;
                continue;
            }
            b')' => {
                paren_depth = paren_depth.saturating_sub(1);
                i += 1;
                continue;
            }
            b'[' => {
                bracket_depth += 1;
                i += 1;
                continue;
            }
            b']' => {
                bracket_depth = bracket_depth.saturating_sub(1);
                i += 1;
                continue;
            }
            _ => {}
        }

        if paren_depth == 0
            && bracket_depth == 0
            && bytes[i..].starts_with(b"today")
            && (i == 0 || !(is_ident_char(bytes[i - 1]) || bytes[i - 1] == b':'))
        {
            let j = i + "today".len();
            if j >= len || !is_ident_char(bytes[j]) {
                let mut k = j;
                while k < len && matches!(bytes[k], b' ' | b'\t') {
                    k += 1;
                }
                if k < len && bytes[k] == b':' && (k + 1 >= len || bytes[k + 1] != b':') {
                    let line_end = body[i..].find('\n').map_or(len, |off| i + off);
                    let line_text = &body[i..line_end];
                    if !line_text.contains("[ALLOW-PUBLIC-TODAY]") {
                        violations.push(format!(
                            "{rel_path}:{line}: non-stage `today:` prop in user-facing codegen (mark `#[story(stage)]` or add `// [ALLOW-PUBLIC-TODAY]`)"
                        ));
                    }
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }

    violations
}

/// Scan `src` for banned closure wrappers (`Callback::new(`, `EventHandler::new(`,
/// `Button::AsyncAction::new(`), ignoring comments.
fn find_banned_closure_wrappers(label: &str, src: &str) -> Vec<String> {
    let mut violations = Vec::new();
    for (idx, line) in src.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        for banned in BANNED_CLOSURE_WRAPPERS {
            if line.contains(banned) {
                violations.push(format!(
                    "{label}:{}: banned closure wrapper `{banned}` (pass a bare closure instead)",
                    idx + 1
                ));
            }
        }
    }
    violations
}

/// Scan story source files for `Some(...)` codegen generators (`fn rsx_some`,
/// `format!("Some(`, `String::from("Some(`, `code = "Some(`, `default = Some(`).
fn find_banned_story_some_generators(rel_path: &str, src: &str) -> Vec<String> {
    let mut violations = Vec::new();
    for (idx, line) in src.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") || line.contains("[ALLOW-SOME-PROP]") {
            continue;
        }
        for pattern in BANNED_STORY_SOME_GENERATORS {
            if line.contains(pattern) {
                violations.push(format!(
                    "{rel_path}:{}: banned `Some(...)` story codegen generator `{pattern}`",
                    idx + 1
                ));
            }
        }
    }
    violations
}

#[test]
fn guard10_no_unnecessary_some_props_or_closure_wrappers() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut violations = Vec::new();

    // 1. Story sources (excluding generated snippets/)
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
        for (start_line, body) in extract_rsx_macro_and_story_blocks(&src) {
            violations.extend(find_unnecessary_some_props_in_rsx(&rel, start_line, body));
        }
        violations.extend(find_banned_story_some_generators(&rel, &src));
        violations.extend(find_banned_closure_wrappers(&rel, &src));
        violations.extend(find_banned_value_wrappers(&rel, &src));
    }

    // 2. Canonical snippets (`src/stories/snippets/*.rs`)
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
        for (start_line, body) in extract_rsx_macro_and_story_blocks(&src) {
            violations.extend(find_unnecessary_some_props_in_rsx(&rel, start_line, body));
        }
        violations.extend(find_banned_closure_wrappers(&rel, &src));
        violations.extend(find_banned_value_wrappers(&rel, &src));
    }

    // 3. Pages (`src/pages/**/*.rs`)
    let mut page_files = Vec::new();
    collect_rs_files(&manifest_dir.join("src").join("pages"), None, &mut page_files);
    page_files.sort();
    for path in &page_files {
        let rel = path
            .strip_prefix(manifest_dir)
            .unwrap_or(path)
            .display()
            .to_string();
        let src = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        for (start_line, body) in extract_rsx_macro_and_story_blocks(&src) {
            violations.extend(find_unnecessary_some_props_in_rsx(&rel, start_line, body));
        }
        violations.extend(find_banned_closure_wrappers(&rel, &src));
    }

    // 4. Rendered Headless and Styled codegen for every registered story
    for entry in all_stories() {
        let slug = entry.meta().slug;
        let ctx = StoryContext::headless(entry.instantiate());
        for (mode, code) in [
            ("headless", ctx.render_codegen(None, false)),
            ("styled", ctx.render_styled_codegen(None, false)),
        ] {
            let label = format!("{slug} ({mode} codegen)");
            for (start_line, body) in extract_rsx_macro_and_story_blocks(&code) {
                violations.extend(find_unnecessary_some_props_in_rsx(&label, start_line, body));
                violations.extend(find_public_today_props_in_rsx(&label, start_line, body));
            }
            violations.extend(find_banned_closure_wrappers(&label, &code));
            violations.extend(find_banned_value_wrappers(&label, &code));
        }
    }

    assert!(
        violations.is_empty(),
        "Guard 10 violations ({}):\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn guard10_self_tests() {
    // Rejects unnecessary `Some(...)` on RSX component props
    let bad_rsx = r#"
        rsx! {
            Slider {
                large_step: Some(200.0),
                default_value: 25.0,
            }
        }
    "#;
    let blocks = extract_rsx_macro_and_story_blocks(bad_rsx);
    assert_eq!(blocks.len(), 1);
    let hits = find_unnecessary_some_props_in_rsx("synthetic.rs", blocks[0].0, blocks[0].1);
    assert_eq!(hits.len(), 1, "expected 1 hit, got: {hits:?}");
    assert!(hits[0].contains("`large_step`"));

    // Allows non-RSX `Some(...)` inside event handlers, dynamic `if/else`, `Some(None)`, and explicit allowlist
    let good_rsx = r#"
        rsx! {
            Progress {
                value: if indet { None } else { Some(50.0) },
                on_click: move |_| {
                    manager.add("", Some(Toast::Options { description: Some("ok".into()) }));
                    log.record_transition(0, "x", "a", "b", Some(String::from("note")));
                },
            }
            Combobox {
                value: Some(None),
                other: Some(123), // [ALLOW-SOME-PROP]
            }
        }
    "#;
    let blocks = extract_rsx_macro_and_story_blocks(good_rsx);
    assert_eq!(blocks.len(), 1);
    let hits = find_unnecessary_some_props_in_rsx("synthetic.rs", blocks[0].0, blocks[0].1);
    assert!(hits.is_empty(), "expected 0 hits on valid RSX, got: {hits:?}");

    // Rejects banned closure wrappers and story `Some(` generators
    let bad_wrappers = r#"
        normalize_value: Callback::new(|v: String| v),
        on_press: EventHandler::new(|_| {}),
        on_action: Button::AsyncAction::new(|_| async {}),
    "#;
    assert_eq!(find_banned_closure_wrappers("synthetic.rs", bad_wrappers).len(), 3);

    let bad_gen = r#"
        #[story(default = Some(false))]
        #[story(code = "Some(true)")]
        pub fn rsx_some(self) -> String { format!("Some({})", x) }
    "#;
    assert_eq!(find_banned_story_some_generators("synthetic.rs", bad_gen).len(), 4);

    let bad_val_wrappers = r#"
        default_value: DateRange::new(Option::from(start), Option::from(end)),
        let a = DateValue::Date(d);
        let b = TimeValue::Time(t);
    "#;
    assert_eq!(find_banned_value_wrappers("synthetic.rs", bad_val_wrappers).len(), 3);

    let bad_today = r#"
        rsx! {
            Calendar {
                today: Calendar::Date::from_ymd_clamped(2026, 5, 14),
            }
            Calendar {
                today: Calendar::Date::from_ymd_clamped(2026, 5, 14), // [ALLOW-PUBLIC-TODAY]
            }
        }
    "#;
    let blocks = extract_rsx_macro_and_story_blocks(bad_today);
    assert_eq!(find_public_today_props_in_rsx("synthetic.rs", blocks[0].0, blocks[0].1).len(), 1);
}
