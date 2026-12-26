pub(super) fn collect_rs_files(dir: &std::path::Path, skip_dir_name: Option<&str>, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(skip) = skip_dir_name
                && path.file_name().and_then(|n| n.to_str()) == Some(skip)
            {
                continue;
            }
            collect_rs_files(&path, skip_dir_name, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Extract Rust string literals (`"..."` and `r#"..."#`) while skipping comments and char literals.
pub(super) fn extract_string_literals(src: &str) -> Vec<(usize, String)> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut line = 1usize;
    let mut out = Vec::new();

    while i < len {
        if bytes[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        // Line comment
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            i += 2;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Block comment (supports nesting)
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            let mut depth = 1usize;
            while i < len && depth > 0 {
                if bytes[i] == b'\n' {
                    line += 1;
                    i += 1;
                } else if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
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
                let start_line = line;
                j += 1;
                let content_start = j;
                while j < len {
                    if bytes[j] == b'\n' {
                        line += 1;
                    }
                    if bytes[j] == b'"' {
                        let mut k = j + 1;
                        let mut matched = 0usize;
                        while matched < hashes && k < len && bytes[k] == b'#' {
                            matched += 1;
                            k += 1;
                        }
                        if matched == hashes {
                            out.push((start_line, src[content_start..j].to_string()));
                            i = k;
                            break;
                        }
                    }
                    j += 1;
                }
                if j >= len {
                    i = len;
                }
                continue;
            }
        }
        // Char literal (skip so `'"'` does not start a string)
        if bytes[i] == b'\'' {
            if i + 2 < len && bytes[i + 1] == b'\\' {
                let mut j = i + 3;
                while j < len && bytes[j] != b'\'' && bytes[j] != b'\n' && j - i <= 10 {
                    j += 1;
                }
                if j < len && bytes[j] == b'\'' {
                    i = j + 1;
                    continue;
                }
            } else if i + 2 < len && bytes[i + 2] == b'\'' {
                i += 3;
                continue;
            }
            i += 1;
            continue;
        }
        // Normal string literal
        if bytes[i] == b'"' {
            let start_line = line;
            i += 1;
            let mut buf = String::new();
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    let next = bytes[i + 1];
                    if next == b'\n' {
                        line += 1;
                    }
                    buf.push(next as char);
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                if bytes[i] == b'\n' {
                    line += 1;
                }
                let ch = src[i..].chars().next().unwrap();
                buf.push(ch);
                i += ch.len_utf8();
            }
            out.push((start_line, buf));
            continue;
        }
        i += 1;
    }

    out
}

/// Skip a comment or string/char literal starting at `i` in `src`, returning the new index and newlines crossed.
pub(super) fn skip_non_code_at(src: &str, i: usize) -> Option<(usize, usize)> {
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

/// Extracts all `story_rsx! { ... }` blocks from `src` as `(start_line, body_with_lines)`.
pub(super) fn extract_story_rsx_blocks(src: &str) -> Vec<(usize, String)> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let needle = b"story_rsx!";
    let mut i = 0;
    let mut line = 1usize;
    let mut blocks = Vec::new();

    while i < len {
        if let Some((next_i, nl)) = skip_non_code_at(src, i) {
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
            while j < len {
                if let Some((next_j, nl)) = skip_non_code_at(src, j) {
                    j = next_j;
                    brace_line += nl;
                    continue;
                }
                if bytes[j].is_ascii_whitespace() {
                    if bytes[j] == b'\n' {
                        brace_line += 1;
                    }
                    j += 1;
                } else {
                    break;
                }
            }
            if j < len && bytes[j] == b'{' {
                let start = j + 1;
                let mut depth = 1usize;
                j += 1;
                let mut end_line = brace_line;
                while j < len && depth > 0 {
                    if let Some((next_j, nl)) = skip_non_code_at(src, j) {
                        j = next_j;
                        end_line += nl;
                        continue;
                    }
                    match bytes[j] {
                        b'\n' => {
                            end_line += 1;
                            j += 1;
                        }
                        b'{' => {
                            depth += 1;
                            j += 1;
                        }
                        b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                blocks.push((brace_line, src[start..j].to_string()));
                            }
                            j += 1;
                        }
                        _ => j += 1,
                    }
                }
                line = end_line;
                i = j;
                continue;
            }
        }
        i += 1;
    }

    blocks
}

/// Extract balanced `tag { ... }` RSX element blocks from `src`.
pub(super) fn extract_rsx_blocks(src: &str, tag: &str) -> Vec<(usize, String)> {
    let bytes = src.as_bytes();
    let tag_bytes = tag.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut line = 1usize;
    let mut out = Vec::new();

    while i < len {
        if let Some((next_i, nl)) = skip_non_code_at(src, i) {
            i = next_i;
            line += nl;
            continue;
        }
        if bytes[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(tag_bytes) {
            let before_ok = i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric()
                    || bytes[i - 1] == b'_'
                    || bytes[i - 1] == b':');
            let after_idx = i + tag_bytes.len();
            let after_ok = after_idx >= len
                || !(bytes[after_idx].is_ascii_alphanumeric()
                    || bytes[after_idx] == b'_'
                    || bytes[after_idx] == b':');
            if before_ok && after_ok {
                let mut j = after_idx;
                while j < len && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < len && bytes[j] == b'{' {
                    let start_line = line;
                    let body_start = j + 1;
                    let mut k = body_start;
                    let mut depth = 1usize;
                    while k < len && depth > 0 {
                        if let Some((next_k, _)) = skip_non_code_at(src, k) {
                            k = next_k;
                            continue;
                        }
                        if bytes[k] == b'{' {
                            depth += 1;
                        } else if bytes[k] == b'}' {
                            depth -= 1;
                            if depth == 0 {
                                out.push((start_line, src[body_start..k].to_string()));
                                break;
                            }
                        }
                        k += 1;
                    }
                }
            }
        }
        i += 1;
    }

    out
}

/// Check if an RSX block has a top-level (brace-depth 0) prop `prop_name:`.
pub(super) fn block_has_top_level_prop(body: &str, prop_name: &str) -> bool {
    let bytes = body.as_bytes();
    let prop_bytes = prop_name.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut depth = 0usize;

    while i < len {
        if let Some((next_i, _)) = skip_non_code_at(body, i) {
            i = next_i;
            continue;
        }
        match bytes[i] {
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
        if depth == 0 && bytes[i..].starts_with(prop_bytes) {
            let before_ok = i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric()
                    || bytes[i - 1] == b'_'
                    || bytes[i - 1] == b'#');
            let after_idx = i + prop_bytes.len();
            if before_ok {
                let mut j = after_idx;
                while j < len && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < len && bytes[j] == b':' && (j + 1 >= len || bytes[j + 1] != b':') {
                    return true;
                }
            }
        }
        i += 1;
    }

    false
}

/// Check if an RSX block body contains a wrapped element/component invocation (`name {`).
pub(super) fn block_contains_control_element(body: &str, control: &str) -> bool {
    let bytes = body.as_bytes();
    let ctrl_bytes = control.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        if let Some((next_i, _)) = skip_non_code_at(body, i) {
            i = next_i;
            continue;
        }
        if bytes[i..].starts_with(ctrl_bytes) {
            let before_ok = i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric()
                    || bytes[i - 1] == b'_'
                    || bytes[i - 1] == b':');
            let after_idx = i + ctrl_bytes.len();
            let after_ok = after_idx >= len
                || !(bytes[after_idx].is_ascii_alphanumeric()
                    || bytes[after_idx] == b'_'
                    || bytes[after_idx] == b':');
            if before_ok && after_ok {
                let mut j = after_idx;
                while j < len && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < len && bytes[j] == b'{' {
                    return true;
                }
            }
        }
        i += 1;
    }

    false
}
