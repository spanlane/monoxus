use std::collections::HashMap;
use std::path::PathBuf;

use monoxus_site::api_schema::{all_component_docs, part_display_name};

use super::scanner::{collect_rs_files, extract_story_rsx_blocks, skip_non_code_at};

const ALLOW_ANNOTATION: &str = "// [ALLOW-DEFAULT-PROP]";

const NUMERIC_SUFFIXES: &[&str] = &[
    "usize", "isize", "u128", "i128", "u64", "i64", "u32", "i32", "u16", "i16", "u8", "i8",
    "f64", "f32",
];

type DefaultMap = HashMap<(String, String), String>;

struct ScanCtx<'a> {
    path_label: &'a str,
    file_lines: Vec<&'a str>,
    defaults: &'a DefaultMap,
    violations: Vec<String>,
}

fn build_api_schema_defaults() -> DefaultMap {
    let mut map = DefaultMap::new();
    for doc in all_component_docs() {
        for part in doc.parts {
            let display = part_display_name(doc, part);
            for prop in part.props {
                let Some(default_raw) = prop.default else {
                    continue;
                };
                let normalized = normalize_expr(default_raw);
                if normalized.is_empty() {
                    continue;
                }
                map.insert((display.clone(), prop.name.to_string()), normalized.clone());
                map.insert((part.name.to_string(), prop.name.to_string()), normalized);
            }
        }
    }
    map
}

fn is_raw_string_start(bytes: &[u8], i: usize) -> bool {
    let mut j = i + 1;
    while j < bytes.len() && bytes[j] == b'#' {
        j += 1;
    }
    j < bytes.len() && bytes[j] == b'"'
}

/// Normalize a Rust prop expression or `PropDoc.default` for structural equality comparison:
/// strips comments, removes whitespace outside string/char literals, trims trailing commas,
/// and strips Rust numeric type suffixes (`_f32`, `_u64`, `usize`, etc.).
fn normalize_expr(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut out = String::with_capacity(len);

    while i < len {
        if i + 1 < len
            && bytes[i] == b'/'
            && matches!(bytes[i + 1], b'/' | b'*')
            && let Some((next_i, _)) = skip_non_code_at(raw, i)
        {
            i = next_i;
            continue;
        }
        if (bytes[i] == b'"'
            || bytes[i] == b'\''
            || (bytes[i] == b'r'
                && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
                && is_raw_string_start(bytes, i)))
            && let Some((next_i, _)) = skip_non_code_at(raw, i)
        {
            out.push_str(&raw[i..next_i]);
            i = next_i;
            continue;
        }
        if bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if bytes[i].is_ascii_digit()
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
        {
            let start = i;
            while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                i += 1;
            }
            if i + 1 < len && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                    i += 1;
                }
            }
            let mut num_end = i;
            let mut suffix_end = i;
            while suffix_end < len
                && (bytes[suffix_end].is_ascii_alphanumeric() || bytes[suffix_end] == b'_')
            {
                suffix_end += 1;
            }
            let tail = &raw[i..suffix_end];
            if !tail.is_empty() && NUMERIC_SUFFIXES.contains(&tail.trim_start_matches('_')) {
                while num_end > start && bytes[num_end - 1] == b'_' {
                    num_end -= 1;
                }
            } else {
                num_end = suffix_end;
            }
            out.push_str(&raw[start..num_end]);
            i = suffix_end;
            continue;
        }

        let ch = raw[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    while out.ends_with(',') {
        out.pop();
    }
    out
}

fn story_attr_has_default_if_true(inner: &str) -> bool {
    let bytes = inner.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut depth = 0usize;
    let mut item_start = 0usize;

    while i <= len {
        if i < len {
            if let Some((next_i, _)) = skip_non_code_at(inner, i) {
                i = next_i;
                continue;
            }
            match bytes[i] {
                b'(' | b'[' | b'{' => {
                    depth += 1;
                    i += 1;
                    continue;
                }
                b')' | b']' | b'}' => {
                    depth = depth.saturating_sub(1);
                    i += 1;
                    continue;
                }
                b',' if depth == 0 => {}
                _ => {
                    i += 1;
                    continue;
                }
            }
        }
        if let Some((lhs, rhs)) = inner[item_start..i].trim().split_once('=')
            && lhs.trim() == "default_if"
            && normalize_expr(rhs) == "true"
        {
            return true;
        }
        i += 1;
        item_start = i;
    }

    false
}

fn skip_ws_and_comments(src: &str, i: &mut usize, line: &mut usize) {
    let bytes = src.as_bytes();
    let len = bytes.len();
    while *i < len {
        if bytes[*i] == b'/'
            && let Some((next_i, nl)) = skip_non_code_at(src, *i)
        {
            *i = next_i;
            *line += nl;
            continue;
        }
        if bytes[*i].is_ascii_whitespace() {
            if bytes[*i] == b'\n' {
                *line += 1;
            }
            *i += 1;
        } else {
            break;
        }
    }
}

fn find_matching_delim(src: &str, open_idx: usize, open: u8, close: u8) -> Option<(usize, usize)> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = open_idx + 1;
    let mut depth = 1usize;
    let mut nl = 0usize;

    while i < len && depth > 0 {
        if let Some((next_i, crossed)) = skip_non_code_at(src, i) {
            i = next_i;
            nl += crossed;
            continue;
        }
        if bytes[i] == b'\n' {
            nl += 1;
        } else if bytes[i] == open {
            depth += 1;
        } else if bytes[i] == close {
            depth -= 1;
            if depth == 0 {
                return Some((i, nl));
            }
        }
        i += 1;
    }
    None
}

fn extract_rsx_section(block_start_line: usize, body: &str) -> Option<(usize, &str)> {
    let bytes = body.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut line = block_start_line;
    let mut depth = 0usize;

    while i < len {
        if let Some((next_i, nl)) = skip_non_code_at(body, i) {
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
            b'{' | b'(' | b'[' => {
                depth += 1;
                i += 1;
                continue;
            }
            b'}' | b')' | b']' => {
                depth = depth.saturating_sub(1);
                i += 1;
                continue;
            }
            _ => {}
        }
        if depth == 0
            && bytes[i..].starts_with(b"rsx")
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
            && (i + 3 >= len || !(bytes[i + 3].is_ascii_alphanumeric() || bytes[i + 3] == b'_'))
        {
            let mut j = i + 3;
            let mut cur_line = line;
            skip_ws_and_comments(body, &mut j, &mut cur_line);
            if j < len && bytes[j] == b':' && (j + 1 >= len || bytes[j + 1] != b':') {
                j += 1;
                skip_ws_and_comments(body, &mut j, &mut cur_line);
                if j < len
                    && bytes[j] == b'{'
                    && let Some((close_idx, _)) = find_matching_delim(body, j, b'{', b'}')
                {
                    return Some((cur_line, &body[j + 1..close_idx]));
                }
            }
        }
        i += 1;
    }
    None
}

fn parse_ident_or_path(src: &str, start: usize) -> Option<(&str, usize)> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let parse_one = |mut p: usize| -> Option<usize> {
        if p + 2 < len && bytes[p] == b'r' && bytes[p + 1] == b'#' {
            p += 2;
        }
        if p >= len || !(bytes[p].is_ascii_alphabetic() || bytes[p] == b'_') {
            return None;
        }
        p += 1;
        while p < len && (bytes[p].is_ascii_alphanumeric() || bytes[p] == b'_') {
            p += 1;
        }
        Some(p)
    };

    let mut i = parse_one(start)?;
    while i + 2 < len && bytes[i] == b':' && bytes[i + 1] == b':' {
        let Some(next_i) = parse_one(i + 2) else {
            break;
        };
        i = next_i;
    }
    Some((&src[start..i], i))
}

fn find_control_flow_brace(src: &str, start: usize) -> Option<(usize, usize)> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let (mut i, mut p_depth, mut b_depth, mut nl) = (start, 0usize, 0usize, 0usize);

    while i < len {
        if let Some((next_i, crossed)) = skip_non_code_at(src, i) {
            i = next_i;
            nl += crossed;
            continue;
        }
        match bytes[i] {
            b'\n' => nl += 1,
            b'(' => p_depth += 1,
            b')' => p_depth = p_depth.saturating_sub(1),
            b'[' => b_depth += 1,
            b']' => b_depth = b_depth.saturating_sub(1),
            b'{' if p_depth == 0 && b_depth == 0 => return Some((i, nl)),
            _ => {}
        }
        i += 1;
    }
    None
}

fn scan_prop_rhs_end(src: &str, start: usize) -> (usize, usize) {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let (mut i, mut depth, mut nl) = (start, 0usize, 0usize);

    while i < len {
        if let Some((next_i, crossed)) = skip_non_code_at(src, i) {
            i = next_i;
            nl += crossed;
            continue;
        }
        match bytes[i] {
            b'\n' => nl += 1,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                if depth == 0 {
                    return (i, nl);
                }
                depth -= 1;
            }
            b',' if depth == 0 => return (i, nl),
            _ => {}
        }
        i += 1;
    }
    (len, nl)
}

impl<'a> ScanCtx<'a> {
    fn has_allow_annotation(&self, start_line: usize, end_line: usize) -> bool {
        let check_start = start_line.saturating_sub(1).max(1);
        (check_start..=end_line).any(|ln| {
            self.file_lines
                .get(ln.saturating_sub(1))
                .is_some_and(|line| line.contains(ALLOW_ANNOTATION))
        })
    }

    fn scan_nested_rsx_macros(&mut self, expr: &str, expr_start_line: usize) {
        let bytes = expr.as_bytes();
        let len = bytes.len();
        let needle = b"rsx!";
        let mut i = 0;
        let mut line = expr_start_line;

        while i < len {
            if let Some((next_i, nl)) = skip_non_code_at(expr, i) {
                i = next_i;
                line += nl;
                continue;
            }
            if bytes[i] == b'\n' {
                line += 1;
                i += 1;
                continue;
            }
            if bytes[i..].starts_with(needle)
                && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
            {
                let mut j = i + needle.len();
                let mut brace_line = line;
                skip_ws_and_comments(expr, &mut j, &mut brace_line);
                if j < len
                    && bytes[j] == b'{'
                    && let Some((close_idx, crossed)) = find_matching_delim(expr, j, b'{', b'}')
                {
                    self.scan_rsx_body(&expr[j + 1..close_idx], brace_line, None);
                    i = close_idx + 1;
                    line = brace_line + crossed;
                    continue;
                }
            }
            i += 1;
        }
    }

    fn scan_rsx_body(&mut self, body: &str, start_line: usize, current_tag: Option<&str>) {
        let bytes = body.as_bytes();
        let len = bytes.len();
        let mut i = 0;
        let mut line = start_line;
        let mut pending_story_attr = false;

        while i < len {
            skip_ws_and_comments(body, &mut i, &mut line);
            if i >= len {
                break;
            }

            if bytes[i] == b'#'
                && i + 1 < len
                && bytes[i + 1] == b'['
                && let Some((close_idx, crossed)) = find_matching_delim(body, i + 1, b'[', b']')
            {
                let attr_inner = body[i + 2..close_idx].trim();
                if let Some(after_story) = attr_inner.strip_prefix("story")
                    && let Some(paren_inner) = after_story
                        .trim_start()
                        .strip_prefix('(')
                        .and_then(|s| s.strip_suffix(')'))
                {
                    pending_story_attr = true;
                    if story_attr_has_default_if_true(paren_inner) {
                        self.violations.push(format!(
                            "{}:{line}: [Rule 14a] `#[story(default_if = true)]` is forbidden; remove the dead always-default prop instead",
                            self.path_label
                        ));
                    }
                }
                i = close_idx + 1;
                line += crossed;
                continue;
            }

            if bytes[i] == b'{' {
                pending_story_attr = false;
                if let Some((close_idx, crossed)) = find_matching_delim(body, i, b'{', b'}') {
                    self.scan_nested_rsx_macros(&body[i + 1..close_idx], line);
                    i = close_idx + 1;
                    line += crossed;
                    continue;
                }
                i += 1;
                continue;
            }

            if bytes[i] == b'.' && i + 1 < len && bytes[i + 1] == b'.' {
                pending_story_attr = false;
                let (end_idx, nl) = scan_prop_rhs_end(body, i + 2);
                i = end_idx + usize::from(end_idx < len && bytes[end_idx] == b',');
                line += nl;
                continue;
            }

            if (bytes[i] == b'"' || (bytes[i] == b'r' && is_raw_string_start(bytes, i)))
                && let Some((next_i, crossed)) = skip_non_code_at(body, i)
            {
                pending_story_attr = false;
                i = next_i;
                line += crossed;
                let (mut look, mut look_line) = (i, line);
                skip_ws_and_comments(body, &mut look, &mut look_line);
                if look < len && bytes[look] == b':' && (look + 1 >= len || bytes[look + 1] != b':')
                {
                    let (rhs_end, rhs_nl) = scan_prop_rhs_end(body, look + 1);
                    i = rhs_end + usize::from(rhs_end < len && bytes[rhs_end] == b',');
                    line = look_line + rhs_nl;
                }
                continue;
            }

            if let Some((ident, ident_end)) = parse_ident_or_path(body, i) {
                let token_line = line;

                if matches!(ident, "for" | "if" | "else") {
                    pending_story_attr = false;
                    let (mut j, mut cur_line) = (ident_end, line);
                    if ident == "else" {
                        skip_ws_and_comments(body, &mut j, &mut cur_line);
                        if j < len
                            && bytes[j] == b'{'
                            && let Some((close_idx, crossed)) =
                                find_matching_delim(body, j, b'{', b'}')
                        {
                            self.scan_rsx_body(&body[j + 1..close_idx], cur_line, None);
                            i = close_idx + 1;
                            line = cur_line + crossed;
                        } else {
                            i = j;
                            line = cur_line;
                        }
                        continue;
                    }
                    if let Some((brace_idx, header_nl)) = find_control_flow_brace(body, j) {
                        cur_line += header_nl;
                        if let Some((close_idx, crossed)) =
                            find_matching_delim(body, brace_idx, b'{', b'}')
                        {
                            self.scan_rsx_body(&body[brace_idx + 1..close_idx], cur_line, None);
                            i = close_idx + 1;
                            line = cur_line + crossed;
                            continue;
                        }
                    }
                }

                let (mut look, mut look_line) = (ident_end, line);
                skip_ws_and_comments(body, &mut look, &mut look_line);

                if look < len
                    && bytes[look] == b'{'
                    && let Some((close_idx, crossed)) = find_matching_delim(body, look, b'{', b'}')
                {
                    pending_story_attr = false;
                    self.scan_rsx_body(&body[look + 1..close_idx], look_line, Some(ident));
                    i = close_idx + 1;
                    line = look_line + crossed;
                    continue;
                }

                if look < len && bytes[look] == b':' && (look + 1 >= len || bytes[look + 1] != b':')
                {
                    let (rhs_end, rhs_nl) = scan_prop_rhs_end(body, look + 1);
                    let rhs_raw = &body[look + 1..rhs_end];
                    let prop_end_line = look_line + rhs_nl;
                    self.scan_nested_rsx_macros(rhs_raw, look_line);

                    if !pending_story_attr
                        && let Some(tag) = current_tag
                        && let Some(default_norm) =
                            self.defaults.get(&(tag.to_string(), ident.to_string()))
                        && !self.has_allow_annotation(token_line, prop_end_line)
                    {
                        let rhs_norm = normalize_expr(rhs_raw);
                        if rhs_norm == *default_norm || rhs_norm == format!("Some({default_norm})")
                        {
                            self.violations.push(format!(
                                "{}:{token_line}: [Rule 14b] redundant hardcoded default prop `{tag} {{ {ident}: {} }}` matches api_schema default `{default_norm}` (omit it or add `{ALLOW_ANNOTATION}`)",
                                self.path_label,
                                rhs_raw.trim()
                            ));
                        }
                    }

                    pending_story_attr = false;
                    i = rhs_end + usize::from(rhs_end < len && bytes[rhs_end] == b',');
                    line = prop_end_line;
                    continue;
                }

                pending_story_attr = false;
                i = look + usize::from(look < len && bytes[look] == b',');
                line = look_line;
                continue;
            }

            if bytes[i] == b'\n' {
                line += 1;
            }
            i += 1;
        }
    }
}

fn check_redundant_default_props(path_label: &str, src: &str, defaults: &DefaultMap) -> Vec<String> {
    let mut ctx = ScanCtx {
        path_label,
        file_lines: src.lines().collect(),
        defaults,
        violations: Vec::new(),
    };
    for (block_start_line, body) in extract_story_rsx_blocks(src) {
        if let Some((rsx_line, rsx_body)) = extract_rsx_section(block_start_line, &body) {
            ctx.scan_rsx_body(rsx_body, rsx_line, None);
        }
    }
    ctx.violations
}

#[test]
fn guard14_no_redundant_default_props_in_stories() {
    let defaults = build_api_schema_defaults();
    assert!(
        defaults.len() > 100,
        "expected populated api_schema defaults map, got {}",
        defaults.len()
    );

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
        violations.extend(check_redundant_default_props(&rel, &src, &defaults));
    }

    assert!(
        violations.is_empty(),
        "Guard 14 redundant default prop violations ({}):\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn guard14_self_tests() {
    let defaults = build_api_schema_defaults();

    // 1. Rule 14a: `#[story(default_if = true)]` rejected
    let bad_14a = r#"
        story_rsx! {
            state: |state: &S, _ctx|
            rsx: {
                Drawer {
                    #[story(default_if = true)]
                    direction: Drawer::Direction::Bottom,
                    #[story(
                        default_if=true,
                        code = "Drawer::Direction::Bottom"
                    )]
                    dismissible: true,
                }
            }
        }
    "#;
    let v_14a = check_redundant_default_props("test.rs", bad_14a, &defaults);
    assert_eq!(v_14a.len(), 2, "expected 2 Rule 14a violations: {v_14a:?}");
    assert!(v_14a.iter().all(|v| v.contains("[Rule 14a]")), "{v_14a:?}");

    // 2. Rule 14b: hardcoded default props rejected (incl. Some(...) and numeric suffixes)
    let bad_14b = r#"
        story_rsx! {
            state: |state: &S, _ctx|
            rsx: {
                Slider {
                    min: 0.0_f64,
                    Slider::Thumb { index: 0_usize }
                }
                ScrollArea {
                    r#type: ScrollArea::Type::Auto,
                    scroll_hide_delay: 600_u64,
                    ScrollArea::Viewport { disable_implicit_content_element: Some(true) }
                }
                OtpField {
                    validation_type: Some(OtpField::ValidationType::Numeric),
                    OtpField::Separator { decorative: false }
                }
            }
        }
    "#;
    let v_14b = check_redundant_default_props("test.rs", bad_14b, &defaults);
    assert_eq!(v_14b.len(), 7, "expected 7 Rule 14b violations: {v_14b:?}");
    assert!(v_14b.iter().all(|v| v.contains("[Rule 14b]")), "{v_14b:?}");

    // 3. Escape hatch: `// [ALLOW-DEFAULT-PROP]` on same or preceding line
    let allowed = r#"
        story_rsx! {
            state: |state: &S, _ctx|
            rsx: {
                Slider {
                    Slider::Thumb { index: 0, // [ALLOW-DEFAULT-PROP]
                    }
                    Slider::Thumb {
                        // [ALLOW-DEFAULT-PROP]
                        index: 0_usize,
                    }
                }
            }
        }
    "#;
    assert!(check_redundant_default_props("test.rs", allowed, &defaults).is_empty());

    // 4. Control-bound `#[story(...)]` props and non-default hardcoded props pass
    let clean = r#"
        story_rsx! {
            state: |state: &S, _ctx|
            rsx: {
                Slider {
                    min: 10.0,
                    #[story(default = false)]
                    disabled: state.disabled,
                    Slider::Thumb { index: 1 }
                }
                Accordion { multiple: true }
                Tooltip::Provider {
                    #[story(default = 600)]
                    delay: state.delay,
                }
            }
        }
    "#;
    assert!(check_redundant_default_props("test.rs", clean, &defaults).is_empty());
}
