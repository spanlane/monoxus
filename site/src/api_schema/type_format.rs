//! Render-time type formatting for API Reference tables and Markdown exports.
//!
//! Keeps `src/api_schema/*.rs` AST-exact against `monoxus` while presenting
//! closure props uniformly as Rust `FnMut(...)` trait signatures and expanding
//! non-closure `Option<T>` value props to `T | Option<T>`.

/// Strips a leading `Wrapper<...>` generic, returning `(inner, trailing_suffix)`.
///
/// Tracks nested `<...>` while ignoring `->` return-type arrows so nested
/// function signatures never prematurely decrement angle depth.
fn strip_outer_generic<'a>(input: &'a str, wrapper: &str) -> Option<(&'a str, &'a str)> {
    let rest = input.strip_prefix(wrapper)?.strip_prefix('<')?;
    let bytes = rest.as_bytes();
    let mut depth = 1usize;
    let mut close_offset = None;

    for (idx, ch) in rest.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => {
                if idx > 0 && bytes[idx - 1] == b'-' {
                    continue;
                }
                depth -= 1;
                if depth == 0 {
                    close_offset = Some(idx);
                    break;
                }
            }
            _ => {}
        }
    }

    let close_idx = close_offset?;
    Some((&rest[..close_idx], &rest[close_idx + 1..]))
}

/// Splits `Args, Ret` at the first top-level comma (depth 0 across `<>`, `()`, `[]`, `{}`).
fn split_top_level_comma(input: &str) -> Option<(&str, &str)> {
    let bytes = input.as_bytes();
    let mut angle = 0usize;
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut brace = 0usize;

    for (idx, ch) in input.char_indices() {
        match ch {
            '<' => angle += 1,
            '>' => {
                if idx > 0 && bytes[idx - 1] == b'-' {
                    continue;
                }
                angle = angle.saturating_sub(1);
            }
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            '[' => bracket += 1,
            ']' => bracket = bracket.saturating_sub(1),
            '{' => brace += 1,
            '}' => brace = brace.saturating_sub(1),
            ',' if angle == 0 && paren == 0 && bracket == 0 && brace == 0 => {
                return Some((input[..idx].trim(), input[idx + 1..].trim()));
            }
            _ => {}
        }
    }
    None
}

fn format_closure_inner(ty: &str, expanded: bool) -> Option<String> {
    if ty == "Button::AsyncAction" || ty == "monoxus::Button::AsyncAction" {
        return Some(if expanded {
            "FnMut(MouseEvent) -> impl Future<Output = ()> | FnMut() -> impl Future<Output = ()>"
                .to_string()
        } else {
            "FnMut(MouseEvent) -> Future | FnMut() -> Future".to_string()
        });
    }

    if ty == "Command::FilterCallback" || ty == "monoxus::Command::FilterCallback" {
        return Some("FnMut((String, String, Vec<String>)) -> f64".to_string());
    }

    if let Some((arg, suffix)) = strip_outer_generic(ty, "EventHandler")
        && suffix.trim().is_empty()
    {
        return Some(format!("FnMut({})", arg.trim()));
    }

    if let Some((args_ret, suffix)) = strip_outer_generic(ty, "Callback")
        && suffix.trim().is_empty()
    {
        return Some(match split_top_level_comma(args_ret) {
            Some((args, "()")) => format!("FnMut({args})"),
            Some((args, ret)) => format!("FnMut({args}) -> {ret}"),
            None => format!("FnMut({})", args_ret.trim()),
        });
    }

    None
}

fn format_closure_type(ty: &str, expanded: bool) -> Option<String> {
    if let Some((inner, suffix)) = strip_outer_generic(ty, "Option")
        && suffix.trim().is_empty()
        && let Some(formatted) = format_closure_inner(inner.trim(), expanded)
    {
        return Some(formatted);
    }
    format_closure_inner(ty, expanded)
}

/// Formats a `PropDoc.type_simple` string for collapsed API table cells and Markdown export.
///
/// Closure prop types (`EventHandler<T>`, `Callback<Args, Ret>`, `Button::AsyncAction`,
/// `Command::FilterCallback`) render uniformly as `FnMut(...)` signatures; non-closure
/// value types are returned unchanged.
pub fn format_collapsed_type(type_simple: &str) -> String {
    if let Some(closure) = format_closure_type(type_simple.trim(), false) {
        return closure;
    }
    type_simple.to_string()
}

/// Formats a `PropDoc.type_full` string for expanded API table panels.
///
/// Closure prop types render uniformly as `FnMut(...)` (unwrapping outer `Option<...>`
/// with no `Option<Callback/EventHandler>` or `Option<FnMut(...)>` noise). Non-closure
/// leading `Option<T>` value props expand to `T | Option<T>`, preserving any trailing
/// enum variant list `(A | B)` once at the end.
pub fn format_expanded_type(type_full: &str) -> String {
    if let Some(closure) = format_closure_type(type_full.trim(), true) {
        return closure;
    }
    let Some((inner, suffix)) = strip_outer_generic(type_full, "Option") else {
        return type_full.to_string();
    };
    let opt_end = type_full.len() - suffix.len();
    let opt_part = &type_full[..opt_end];
    format!("{inner} | {opt_part}{suffix}")
}
