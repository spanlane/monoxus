use std::fs;
use std::path::{Path, PathBuf};

use dioxus::prelude::*;
use monoxus::{
    Button, Checkbox, DateField, Menu, OtpField, RatingGroup, ScrollArea, Slider, TimeField,
    foundation::date_time::{CalendarDate, CalendarTime},
};

fn collect_dom_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_dom_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Strip `//` line comments and `/* ... */` block comments (preserving line breaks)
/// while respecting string, raw string, and char literals so struct/attribute parsing
/// never gets tripped by comment text.
fn strip_rust_comments(src: &str) -> String {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    while i < len {
        // Line comment
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Nested block comment
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            i += 2;
            let mut depth = 1usize;
            while i < len && depth > 0 {
                if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    if bytes[i] == b'\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        // Raw string literal: r"...", r#"..."#, br#"..."#
        if bytes[i] == b'r'
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
        {
            let mut j = i + 1;
            let mut hashes = 0usize;
            while j < len && bytes[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < len && bytes[j] == b'"' {
                let start = i;
                j += 1;
                while j < len {
                    if bytes[j] == b'"' {
                        let mut k = 0;
                        while k < hashes && j + 1 + k < len && bytes[j + 1 + k] == b'#' {
                            k += 1;
                        }
                        if k == hashes {
                            j += 1 + hashes;
                            break;
                        }
                    }
                    j += 1;
                }
                out.push_str(&src[start..j]);
                i = j;
                continue;
            }
        }
        // Normal string literal
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push_str(&src[start..i.min(len)]);
            continue;
        }
        // Char literal (distinguish from lifetimes like `'static` or `'a`)
        if bytes[i] == b'\'' {
            if i + 2 < len && bytes[i + 1] == b'\\' {
                let start = i;
                i += 2;
                while i < len && bytes[i] != b'\'' && bytes[i] != b'\n' {
                    i += 1;
                }
                if i < len && bytes[i] == b'\'' {
                    i += 1;
                }
                out.push_str(&src[start..i]);
                continue;
            } else if i + 2 < len && bytes[i + 2] == b'\'' {
                out.push_str(&src[i..i + 3]);
                i += 3;
                continue;
            }
        }

        let ch = src[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

#[derive(Debug)]
struct ParsedPropsField {
    line: usize,
    name: String,
    ty: String,
    props_args: Vec<String>,
}

#[derive(Debug)]
struct ParsedPropsStruct {
    name: String,
    fields: Vec<ParsedPropsField>,
}

fn line_number_at(src: &str, byte_idx: usize) -> usize {
    src[..byte_idx.min(src.len())]
        .bytes()
        .filter(|&b| b == b'\n')
        .count()
        + 1
}

fn find_matching_delim(bytes: &[u8], open_idx: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open_idx;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if bytes[i] == open {
            depth += 1;
        } else if bytes[i] == close {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn split_top_level_commas(input: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut angle = 0usize;
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut brace = 0usize;
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i += 2;
                        continue;
                    }
                    if bytes[i] == b'"' {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                continue;
            }
            b'<' => angle += 1,
            b'>' => angle = angle.saturating_sub(1),
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b'[' => bracket += 1,
            b']' => bracket = bracket.saturating_sub(1),
            b'{' => brace += 1,
            b'}' => brace = brace.saturating_sub(1),
            b',' if angle == 0 && paren == 0 && bracket == 0 && brace == 0 => {
                let item = input[start..i].trim();
                if !item.is_empty() {
                    parts.push(item.to_string());
                }
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    let tail = input[start..].trim();
    if !tail.is_empty() {
        parts.push(tail.to_string());
    }
    parts
}

fn derive_includes_props(attr_inner: &str) -> bool {
    let trimmed = attr_inner.trim();
    let Some(rest) = trimmed.strip_prefix("derive") else {
        return false;
    };
    let rest = rest.trim();
    let Some(inner) = rest.strip_prefix('(').and_then(|s| s.strip_suffix(')')) else {
        return false;
    };
    split_top_level_commas(inner).into_iter().any(|item| {
        let last = item.rsplit("::").next().unwrap_or(&item).trim();
        last == "Props"
    })
}

fn extract_props_attr_args(attr_inner: &str) -> Option<Vec<String>> {
    let trimmed = attr_inner.trim();
    let rest = trimmed.strip_prefix("props")?;
    let rest = rest.trim();
    let inner = rest.strip_prefix('(')?.strip_suffix(')')?;
    Some(split_top_level_commas(inner))
}

fn parse_pub_props_structs(clean_src: &str) -> Vec<ParsedPropsStruct> {
    let bytes = clean_src.as_bytes();
    let len = bytes.len();
    let mut results = Vec::new();
    let mut i = 0;

    while i < len {
        // Look for outer attribute `#` `[`
        if bytes[i] == b'#' && i + 1 < len && bytes[i + 1] == b'[' {
            let mut has_props_derive = false;
            let mut cursor = i;

            // Consume contiguous outer attributes
            while cursor < len {
                while cursor < len && bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                if cursor + 1 < len && bytes[cursor] == b'#' && bytes[cursor + 1] == b'[' {
                    let Some(close) = find_matching_delim(bytes, cursor + 1, b'[', b']') else {
                        break;
                    };
                    let inner = &clean_src[cursor + 2..close];
                    if derive_includes_props(inner) {
                        has_props_derive = true;
                    }
                    cursor = close + 1;
                } else {
                    break;
                }
            }

            if has_props_derive {
                while cursor < len && bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                // Strictly require `pub struct ` (not `pub(crate)`, `pub(super)`, or private)
                if clean_src[cursor..].starts_with("pub ") {
                    let after_pub = clean_src[cursor + 4..].trim_start();
                    if let Some(after_struct) = after_pub.strip_prefix("struct ") {
                        let name_start = clean_src.len() - after_struct.len();
                        let mut name_end = name_start;
                        while name_end < len
                            && (bytes[name_end].is_ascii_alphanumeric() || bytes[name_end] == b'_')
                        {
                            name_end += 1;
                        }
                        let struct_name = clean_src[name_start..name_end].to_string();

                        // Find struct body `{ ... }` (skip generics/where clauses)
                        let mut body_open = name_end;
                        let mut angle = 0usize;
                        while body_open < len {
                            match bytes[body_open] {
                                b'<' => angle += 1,
                                b'>' => angle = angle.saturating_sub(1),
                                b'{' if angle == 0 => break,
                                b';' if angle == 0 => {
                                    body_open = len;
                                    break;
                                }
                                _ => {}
                            }
                            body_open += 1;
                        }

                        if body_open < len
                            && bytes[body_open] == b'{'
                            && let Some(body_close) =
                                find_matching_delim(bytes, body_open, b'{', b'}')
                        {
                            let fields =
                                parse_pub_struct_fields(clean_src, body_open + 1, body_close);
                            results.push(ParsedPropsStruct {
                                name: struct_name,
                                fields,
                            });
                            i = body_close + 1;
                            continue;
                        }
                    }
                }
            }
            i = cursor.max(i + 1);
            continue;
        }
        i += 1;
    }

    results
}

fn parse_pub_struct_fields(
    clean_src: &str,
    body_start: usize,
    body_end: usize,
) -> Vec<ParsedPropsField> {
    let bytes = clean_src.as_bytes();
    let mut fields = Vec::new();
    let mut cursor = body_start;

    while cursor < body_end {
        while cursor < body_end && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor >= body_end {
            break;
        }

        let mut props_args = Vec::new();
        while cursor < body_end {
            while cursor < body_end && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            if cursor + 1 < body_end && bytes[cursor] == b'#' && bytes[cursor + 1] == b'[' {
                let Some(close) = find_matching_delim(bytes, cursor + 1, b'[', b']') else {
                    return fields;
                };
                if let Some(args) = extract_props_attr_args(&clean_src[cursor + 2..close]) {
                    props_args.extend(args);
                }
                cursor = close + 1;
            } else {
                break;
            }
        }

        while cursor < body_end && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor >= body_end {
            break;
        }

        let field_start = cursor;
        // Scan until top-level `,` or `body_end`
        let mut angle = 0usize;
        let mut paren = 0usize;
        let mut bracket = 0usize;
        let mut brace = 0usize;
        while cursor < body_end {
            match bytes[cursor] {
                b'<' => angle += 1,
                b'>' => angle = angle.saturating_sub(1),
                b'(' => paren += 1,
                b')' => paren = paren.saturating_sub(1),
                b'[' => bracket += 1,
                b']' => bracket = bracket.saturating_sub(1),
                b'{' => brace += 1,
                b'}' => brace = brace.saturating_sub(1),
                b',' if angle == 0 && paren == 0 && bracket == 0 && brace == 0 => {
                    break;
                }
                _ => {}
            }
            cursor += 1;
        }

        let decl = clean_src[field_start..cursor].trim();
        if cursor < body_end && bytes[cursor] == b',' {
            cursor += 1;
        }

        // Strictly check `pub <field>: <Type>` (ignore `pub(crate)` / private fields)
        let Some(after_pub) = decl.strip_prefix("pub ") else {
            continue;
        };
        let after_pub = after_pub.trim_start();
        let Some((name_part, ty_part)) = after_pub.split_once(':') else {
            continue;
        };
        let field_name = name_part.trim().to_string();
        let field_ty = ty_part.split_whitespace().collect::<Vec<_>>().join(" ");
        fields.push(ParsedPropsField {
            line: line_number_at(clean_src, field_start),
            name: field_name,
            ty: field_ty,
            props_args,
        });
    }

    fields
}

/// If `ty` is `Option<Inner>` (or `std::option::Option<Inner>`), return `Some(Inner)`.
fn strip_option_type(ty: &str) -> Option<&str> {
    let compact = ty.trim();
    let lt = compact.find('<')?;
    let head = compact[..lt].trim();
    let last_seg = head.rsplit("::").next().unwrap_or(head).trim();
    if last_seg != "Option" {
        return None;
    }
    let gt = compact.rfind('>')?;
    Some(compact[lt + 1..gt].trim())
}

/// Return the outer type's last path segment identifier (before any `<...>`).
fn outer_type_ident(ty: &str) -> &str {
    let head = ty.split('<').next().unwrap_or(ty).trim();
    head.rsplit("::").next().unwrap_or(head).trim()
}

fn is_string_type(ty: &str) -> bool {
    let trimmed = ty.trim();
    outer_type_ident(trimmed) == "String" && !trimmed.contains('<')
}

#[test]
fn dom_pub_props_enforce_ergonomics_and_ast_hygiene() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates_dir = manifest_dir.join("crates");

    let mut rs_files = Vec::new();
    for entry in fs::read_dir(&crates_dir)
        .expect("read crates dir")
        .flatten()
    {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if path.is_dir() && name.starts_with("monoxus-dom-") {
            collect_dom_rs_files(&path.join("src"), &mut rs_files);
        }
    }
    rs_files.sort();
    assert!(!rs_files.is_empty(), "expected monoxus-dom-* source files");

    let mut total_structs = 0usize;
    let mut total_fields = 0usize;
    let mut violations = Vec::new();

    for file in rs_files {
        let raw = fs::read_to_string(&file).expect("read DOM source file");
        if !raw.contains("Props") {
            continue;
        }
        let clean = strip_rust_comments(&raw);
        let rel = file
            .strip_prefix(manifest_dir)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");

        for parsed in parse_pub_props_structs(&clean) {
            total_structs += 1;
            for field in parsed.fields {
                total_fields += 1;

                let has_bang_optional = field
                    .props_args
                    .iter()
                    .any(|arg| arg.replace(' ', "") == "!optional");
                let has_into = field.props_args.iter().any(|arg| arg.trim() == "into");
                let has_default = field.props_args.iter().any(|arg| {
                    let t = arg.trim();
                    t == "default" || t.starts_with("default ") || t.starts_with("default=")
                });

                // Rule 1: Reject `#[props(!optional)]` on any public prop.
                if has_bang_optional {
                    violations.push(format!(
                        "{}:{}: `{}.{}` uses forbidden `#[props(!optional)]`",
                        rel, field.line, parsed.name, field.name
                    ));
                }

                if let Some(inner) = strip_option_type(&field.ty) {
                    // Rule 2: Reject `#[props(..., into)]` on non-`String` `Option<T>` fields.
                    if has_into && !is_string_type(inner) {
                        violations.push(format!(
                            "{}:{}: `{}.{}: {}` uses redundant `#[props(..., into)]` on non-String Option<T>",
                            rel, field.line, parsed.name, field.name, field.ty
                        ));
                    }

                    // Rule 4: Require explicit `#[props(default)]` (or `default = ...`) on all public `Option<T>` prop fields.
                    if !has_default {
                        violations.push(format!(
                            "{}:{}: `{}.{}: {}` is missing explicit `#[props(default)]`",
                            rel, field.line, parsed.name, field.name, field.ty
                        ));
                    }
                }

                // Rule 3: Reject type-aliased `*Callback` / `*Handler` fields on pub `#[derive(Props)]` structs.
                let unwrapped = strip_option_type(&field.ty).unwrap_or(&field.ty);
                let ident = outer_type_ident(unwrapped);
                if (ident.ends_with("Callback") || ident.ends_with("Handler"))
                    && ident != "Callback"
                    && ident != "EventHandler"
                {
                    violations.push(format!(
                        "{}:{}: `{}.{}: {}` uses type-aliased callback/handler `{ident}` (spell `Callback<...>` / `EventHandler<...>` literally so Dioxus `looks_like_callback_type` works)",
                        rel, field.line, parsed.name, field.name, field.ty
                    ));
                }
            }
        }
    }

    assert!(
        total_structs > 100 && total_fields > 500,
        "sanity check: expected >100 pub Props structs and >500 fields, parsed {total_structs} structs / {total_fields} fields"
    );
    assert!(
        violations.is_empty(),
        "DOM pub Props AST hygiene violations ({}):\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[component]
fn BareLiteralsAndClosuresContractScenario() -> Element {
    let single_date = CalendarDate::new(2025, 3, 15).expect("valid date");
    let single_time = CalendarTime::new(9, 30, 0, 0).expect("valid time");

    rsx! {
        div {
            Slider {
                id: "dx-slider-single",
                default_value: 25.0,
                Slider::Track {
                    Slider::Indicator {}
                    Slider::Thumb { index: 0 }
                }
            }
            Slider {
                id: "dx-slider-range",
                default_value: [25.0, 45.0],
                Slider::Value { id: "dx-slider-range-value" }
                Slider::Track {
                    Slider::Indicator {}
                    Slider::Thumb { index: 0 }
                    Slider::Thumb { index: 1 }
                }
            }
            Checkbox {
                id: "dx-checkbox",
                checked: true,
                Checkbox::Indicator { "✓" }
            }
            Menu {
                Menu::Trigger { "Menu" }
                Menu::Positioner {
                    Menu::Popup {
                        Menu::CheckboxItem {
                            checked: true,
                            default_checked: false,
                            "Bold"
                        }
                    }
                }
            }
            ScrollArea {
                id: "dx-scroll-area",
                overflow_edge_threshold: 8.0,
                ScrollArea::Viewport { "Scrollable content" }
            }
            RatingGroup {
                id: "dx-rating-static",
                aria_valuetext: "3 stars",
                RatingGroup::Item { index: 1, "★" }
            }
            RatingGroup {
                id: "dx-rating-closure",
                aria_valuetext: |val: f64, max: usize| format!("{val} of {max} stars"),
                RatingGroup::Item { index: 1, "★" }
            }
            OtpField {
                id: "dx-otp",
                pattern: |s: String| s.chars().all(|c| c.is_ascii_digit()),
                OtpField::Input { index: 0 }
            }
            Button {
                id: "dx-btn-1arg",
                on_action: move |_| async move {},
                "Save 1-arg"
            }
            Button {
                id: "dx-btn-0arg",
                on_action: move || async move {},
                "Save 0-arg"
            }
            DateField {
                id: "dx-date-field",
                default_value: single_date,
                DateField::Input {}
            }
            TimeField {
                id: "dx-time-field",
                default_value: single_time,
                TimeField::Input {}
            }
        }
    }
}

#[test]
fn bare_literals_and_async_closures_compile_and_mount() {
    let mut dom = VirtualDom::new(BareLiteralsAndClosuresContractScenario);
    dom.rebuild_in_place();
}

#[cfg(feature = "native")]
#[test]
fn native_bare_literals_and_async_closures_execute_cleanly() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(BareLiteralsAndClosuresContractScenario);

    assert_eq!(harness.text_content("#dx-slider-range-value"), "25 – 45");
    assert_eq!(
        harness.attr("#dx-checkbox", "aria-checked").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#dx-rating-static", "aria-valuetext").as_deref(),
        Some("3 stars")
    );
    assert_eq!(
        harness.attr("#dx-rating-closure", "aria-valuetext").as_deref(),
        Some("0 of 5 stars")
    );
    assert_eq!(
        harness.attr("#dx-btn-1arg", "data-button-root").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#dx-btn-0arg", "data-button-root").as_deref(),
        Some("")
    );
}
