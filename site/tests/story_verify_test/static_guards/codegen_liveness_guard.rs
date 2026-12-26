use std::collections::{HashMap, HashSet};

use monoxus_site::stories::all_stories;
use storybooxus::StoryContext;

use super::scanner::collect_rs_files;

// ---------------------------------------------------------------------------
// Guard 12: Codegen Liveness, Hygiene & `state.`/`ctx.` Leak Guard
// ---------------------------------------------------------------------------

const MUTATING_METHODS: &[&str] = &[
    "set", "write", "with_mut", "toggle", "push", "pop", "clear", "insert", "remove", "retain",
    "extend", "append", "sort", "swap", "truncate", "drain", "splice", "replace", "take",
    "push_str",
];

#[derive(Debug, Clone)]
enum Tok {
    Ident(String),
    Punct(char, bool),
    Str(String),
    Group(char, Vec<Tok>),
}

#[derive(Debug, Clone)]
struct BindingDecl {
    name: String,
    is_mut: bool,
    is_const: bool,
    is_hook: bool,
    is_derived: bool,
    stmt_index: usize,
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}
fn is_ident_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn skip_quoted(src: &str, bytes: &[u8], i: &mut usize) -> String {
    let len = bytes.len();
    *i += 1;
    let mut buf = String::new();
    while *i < len {
        if bytes[*i] == b'\\' && *i + 1 < len {
            buf.push(bytes[*i + 1] as char);
            *i += 2;
            continue;
        }
        if bytes[*i] == b'"' {
            *i += 1;
            break;
        }
        let ch = src[*i..].chars().next().unwrap();
        buf.push(ch);
        *i += ch.len_utf8();
    }
    buf
}

fn tokenize(src: &str) -> Vec<Tok> {
    let mut i = 0;
    tokenize_inner(src, src.as_bytes(), &mut i, None)
}

fn tokenize_inner(src: &str, bytes: &[u8], i: &mut usize, close: Option<u8>) -> Vec<Tok> {
    let len = bytes.len();
    let mut out = Vec::new();
    while *i < len {
        let b = bytes[*i];
        if b.is_ascii_whitespace() {
            *i += 1;
            continue;
        }
        if Some(b) == close {
            *i += 1;
            return out;
        }
        if b == b'/' && *i + 1 < len && bytes[*i + 1] == b'/' {
            *i += 2;
            while *i < len && bytes[*i] != b'\n' {
                *i += 1;
            }
            continue;
        }
        if b == b'/' && *i + 1 < len && bytes[*i + 1] == b'*' {
            *i += 2;
            let mut depth = 1usize;
            while *i < len && depth > 0 {
                if *i + 1 < len && bytes[*i] == b'/' && bytes[*i + 1] == b'*' {
                    depth += 1;
                    *i += 2;
                } else if *i + 1 < len && bytes[*i] == b'*' && bytes[*i + 1] == b'/' {
                    depth -= 1;
                    *i += 2;
                } else {
                    *i += 1;
                }
            }
            continue;
        }
        if b == b'"' {
            out.push(Tok::Str(skip_quoted(src, bytes, i)));
            continue;
        }
        if b == b'\'' {
            if *i + 2 < len && bytes[*i + 1] == b'\\' {
                let mut j = *i + 3;
                while j < len && bytes[j] != b'\'' && bytes[j] != b'\n' && j - *i <= 10 {
                    j += 1;
                }
                if j < len && bytes[j] == b'\'' {
                    *i = j + 1;
                    continue;
                }
            } else if *i + 2 < len && bytes[*i + 2] == b'\'' {
                *i += 3;
                continue;
            }
            *i += 1;
            continue;
        }
        if b == b'r' && *i + 2 < len && bytes[*i + 1] == b'#' && is_ident_start(bytes[*i + 2]) {
            let start = *i;
            *i += 2;
            while *i < len && is_ident_cont(bytes[*i]) {
                *i += 1;
            }
            out.push(Tok::Ident(src[start..*i].to_string()));
            continue;
        }
        if is_ident_start(b) {
            let start = *i;
            *i += 1;
            while *i < len && is_ident_cont(bytes[*i]) {
                *i += 1;
            }
            out.push(Tok::Ident(src[start..*i].to_string()));
            continue;
        }
        if matches!(b, b'{' | b'(' | b'[') {
            let close_b = match b {
                b'{' => b'}',
                b'(' => b')',
                _ => b']',
            };
            *i += 1;
            out.push(Tok::Group(b as char, tokenize_inner(src, bytes, i, Some(close_b))));
            continue;
        }
        if matches!(b, b'}' | b')' | b']') {
            *i += 1;
            continue;
        }
        let joint = *i + 1 < len && bytes[*i + 1].is_ascii_punctuation();
        out.push(Tok::Punct(b as char, joint));
        *i += 1;
    }
    out
}

fn collect_pat_bindings(pat: &syn::Pat, out: &mut Vec<(String, bool)>) {
    match pat {
        syn::Pat::Ident(pi) => {
            out.push((pi.ident.to_string(), pi.mutability.is_some()));
            if let Some((_, sub)) = &pi.subpat {
                collect_pat_bindings(sub, out);
            }
        }
        syn::Pat::Tuple(pt) => pt.elems.iter().for_each(|e| collect_pat_bindings(e, out)),
        syn::Pat::TupleStruct(pts) => pts.elems.iter().for_each(|e| collect_pat_bindings(e, out)),
        syn::Pat::Struct(ps) => ps.fields.iter().for_each(|f| collect_pat_bindings(&f.pat, out)),
        syn::Pat::Slice(ps) => ps.elems.iter().for_each(|e| collect_pat_bindings(e, out)),
        syn::Pat::Reference(pr) => collect_pat_bindings(&pr.pat, out),
        syn::Pat::Type(pt) => collect_pat_bindings(&pt.pat, out),
        syn::Pat::Paren(pp) => collect_pat_bindings(&pp.pat, out),
        syn::Pat::Or(po) => {
            if let Some(first) = po.cases.first() {
                collect_pat_bindings(first, out);
            }
        }
        _ => {}
    }
}

fn expr_contains_hook_call(expr: &syn::Expr) -> bool {
    match expr {
        syn::Expr::Call(call) => {
            if let syn::Expr::Path(ep) = &*call.func
                && ep
                    .path
                    .segments
                    .last()
                    .is_some_and(|s| s.ident.to_string().starts_with("use_"))
            {
                return true;
            }
            expr_contains_hook_call(&call.func) || call.args.iter().any(expr_contains_hook_call)
        }
        syn::Expr::MethodCall(mc) => {
            mc.method.to_string().starts_with("use_")
                || expr_contains_hook_call(&mc.receiver)
                || mc.args.iter().any(expr_contains_hook_call)
        }
        syn::Expr::Block(b) => b.block.stmts.iter().any(|s| match s {
            syn::Stmt::Expr(e, _) => expr_contains_hook_call(e),
            syn::Stmt::Local(l) => l.init.as_ref().is_some_and(|i| expr_contains_hook_call(&i.expr)),
            _ => false,
        }),
        syn::Expr::Reference(r) => expr_contains_hook_call(&r.expr),
        syn::Expr::Unary(u) => expr_contains_hook_call(&u.expr),
        syn::Expr::Paren(p) => expr_contains_hook_call(&p.expr),
        syn::Expr::Cast(c) => expr_contains_hook_call(&c.expr),
        syn::Expr::Try(t) => expr_contains_hook_call(&t.expr),
        _ => false,
    }
}

fn collect_expr_idents(expr: &syn::Expr, out: &mut HashSet<String>) {
    match expr {
        syn::Expr::Path(ep) => {
            if let Some(first) = ep.path.segments.first() { out.insert(first.ident.to_string()); }
        }
        syn::Expr::Call(c) => {
            collect_expr_idents(&c.func, out);
            c.args.iter().for_each(|a| collect_expr_idents(a, out));
        }
        syn::Expr::MethodCall(mc) => {
            collect_expr_idents(&mc.receiver, out);
            mc.args.iter().for_each(|a| collect_expr_idents(a, out));
        }
        syn::Expr::Array(a) => a.elems.iter().for_each(|e| collect_expr_idents(e, out)),
        syn::Expr::Tuple(t) => t.elems.iter().for_each(|e| collect_expr_idents(e, out)),
        syn::Expr::Closure(cl) => collect_expr_idents(&cl.body, out),
        syn::Expr::Binary(b) => { collect_expr_idents(&b.left, out); collect_expr_idents(&b.right, out); }
        syn::Expr::Unary(u) => collect_expr_idents(&u.expr, out),
        syn::Expr::Reference(r) => collect_expr_idents(&r.expr, out),
        syn::Expr::Field(f) => collect_expr_idents(&f.base, out),
        syn::Expr::Index(ix) => { collect_expr_idents(&ix.expr, out); collect_expr_idents(&ix.index, out); }
        syn::Expr::Paren(p) => collect_expr_idents(&p.expr, out),
        syn::Expr::Cast(c) => collect_expr_idents(&c.expr, out),
        syn::Expr::Try(t) => collect_expr_idents(&t.expr, out),
        syn::Expr::If(ie) => {
            collect_expr_idents(&ie.cond, out);
            for s in &ie.then_branch.stmts {
                if let syn::Stmt::Expr(e, _) = s { collect_expr_idents(e, out); }
            }
            if let Some((_, eb)) = &ie.else_branch { collect_expr_idents(eb, out); }
        }
        syn::Expr::Block(b) => for s in &b.block.stmts {
            match s {
                syn::Stmt::Expr(e, _) => collect_expr_idents(e, out),
                syn::Stmt::Local(l) => if let Some(init) = &l.init { collect_expr_idents(&init.expr, out); },
                _ => {}
            }
        },
        syn::Expr::Struct(st) => st.fields.iter().for_each(|f| collect_expr_idents(&f.expr, out)),
        syn::Expr::Macro(m) => tokenize(&m.mac.tokens.to_string()).iter().for_each(|t| collect_tok_idents(t, out)),
        _ => {}
    }
}

fn collect_tok_idents(tok: &Tok, out: &mut HashSet<String>) {
    match tok {
        Tok::Ident(id) => { out.insert(id.clone()); }
        Tok::Group(_, inner) => inner.iter().for_each(|t| collect_tok_idents(t, out)),
        _ => {}
    }
}

fn extract_format_idents(lit: &str, counts: &mut HashMap<String, usize>, leaks: &mut Vec<String>) {
    let bytes = lit.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        if bytes[i] == b'{' {
            if i + 1 < len && bytes[i + 1] == b'{' { i += 2; continue; }
            let start = i + 1;
            let mut j = start;
            while j < len && bytes[j] != b'}' { j += 1; }
            let expr_part = lit[start..j].trim().split(':').next().unwrap_or("").trim();
            if expr_part.starts_with("state.") || expr_part.starts_with("ctx.") {
                leaks.push(format!("`{{{expr_part}}}`"));
            }
            if let Some(root) = expr_part.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next()
                && !root.is_empty() && is_ident_start(root.as_bytes()[0])
            {
                *counts.entry(root.to_string()).or_default() += 1;
            }
            i = if j < len { j + 1 } else { len };
            continue;
        }
        if bytes[i] == b'}' && i + 1 < len && bytes[i + 1] == b'}' { i += 2; continue; }
        i += 1;
    }
}

fn collect_loop_pat_idents(toks: &[Tok], out: &mut Vec<String>) {
    for (i, tok) in toks.iter().enumerate() {
        match tok {
            Tok::Ident(id) if id != "mut" && id != "ref" => {
                let is_path = matches!(toks.get(i + 1), Some(Tok::Punct(':', _)))
                    || (i > 0 && matches!(toks.get(i - 1), Some(Tok::Punct(':', _))));
                if !is_path {
                    out.push(id.clone());
                }
            }
            Tok::Group(_, inner) => collect_loop_pat_idents(inner, out),
            _ => {}
        }
    }
}

fn scan_tokens(
    trees: &[Tok],
    counts: &mut HashMap<String, usize>,
    mutated: &mut HashSet<String>,
    leaks: &mut Vec<String>,
    for_violations: &mut Vec<String>,
) {
    let len = trees.len();
    let mut i = 0;
    while i < len {
        match &trees[i] {
            Tok::Ident(name) => {
                let prev_is_member_or_path = (i > 0 && matches!(&trees[i - 1], Tok::Punct('.', _)))
                    || (i >= 2
                        && matches!(&trees[i - 1], Tok::Punct(':', _))
                        && matches!(&trees[i - 2], Tok::Punct(':', _)));

                if name == "for"
                    && !prev_is_member_or_path
                    && let Some(in_idx) = (i + 1..len)
                        .find(|&j| matches!(&trees[j], Tok::Ident(kw) if kw == "in"))
                    && let Some(body_idx) = (in_idx + 1..len)
                        .find(|&j| matches!(&trees[j], Tok::Group('{', _)))
                {
                    let mut loop_vars = Vec::new();
                    collect_loop_pat_idents(&trees[i + 1..in_idx], &mut loop_vars);
                    scan_tokens(
                        &trees[in_idx + 1..body_idx],
                        counts,
                        mutated,
                        leaks,
                        for_violations,
                    );
                    if let Tok::Group('{', inner) = &trees[body_idx] {
                        let mut body_counts = HashMap::new();
                        scan_tokens(inner, &mut body_counts, mutated, leaks, for_violations);
                        for var in &loop_vars {
                            if !var.starts_with('_')
                                && body_counts.get(var).copied().unwrap_or(0) == 0
                            {
                                for_violations.push(format!("unused `for` loop binding `{var}`"));
                            }
                        }
                        for (k, v) in body_counts {
                            *counts.entry(k).or_default() += v;
                        }
                    }
                    i = body_idx + 1;
                    continue;
                }

                if !prev_is_member_or_path {
                    let is_rsx_prop_key = matches!(trees.get(i + 1), Some(Tok::Punct(':', _)))
                        && !matches!(trees.get(i + 2), Some(Tok::Punct(':' | '=', _)));
                    if !is_rsx_prop_key {
                        *counts.entry(name.clone()).or_default() += 1;
                    }
                    if (name == "state" || name == "ctx")
                        && matches!(trees.get(i + 1), Some(Tok::Punct('.', _)))
                        && let Some(Tok::Ident(field)) = trees.get(i + 2)
                    {
                        leaks.push(format!("`{name}.{field}`"));
                    }
                    if matches!(trees.get(i + 1), Some(Tok::Punct('.', _)))
                        && let Some(Tok::Ident(method)) = trees.get(i + 2)
                        && MUTATING_METHODS.contains(&method.as_str())
                    {
                        mutated.insert(name.clone());
                    }
                    if let Some(Tok::Punct(ch1, joint)) = trees.get(i + 1) {
                        let prev_is_let_lhs = i > 0
                            && matches!(&trees[i - 1], Tok::Ident(kw) if kw == "let" || kw == "mut");
                        let is_assign = !prev_is_let_lhs
                            && ((*ch1 == '='
                                && !matches!(trees.get(i + 2), Some(Tok::Punct('=' | '>', _))))
                                || (matches!(ch1, '+' | '-' | '*' | '/' | '%' | '&' | '|' | '^')
                                    && *joint
                                    && matches!(trees.get(i + 2), Some(Tok::Punct('=', _)))));
                        if is_assign {
                            mutated.insert(name.clone());
                        }
                    }
                }
            }
            Tok::Punct('&', _) => {
                if let Some(Tok::Ident(kw)) = trees.get(i + 1)
                    && kw == "mut"
                    && let Some(Tok::Ident(target)) = trees.get(i + 2)
                {
                    mutated.insert(target.clone());
                }
            }
            Tok::Str(val) => extract_format_idents(val, counts, leaks),
            Tok::Group(_, inner) => scan_tokens(inner, counts, mutated, leaks, for_violations),
            Tok::Punct(_, _) => {}
        }
        i += 1;
    }
}

fn check_rendered_codegen(label: &str, code: &str, allow_preamble_let: bool) -> Vec<String> {
    let mut violations = Vec::new();
    let Some(rsx_pos) = code.find("rsx!") else {
        violations.push(format!("{label}: missing `rsx!` block in rendered codegen"));
        return violations;
    };
    let (preamble_src, rsx_src) = code.split_at(rsx_pos);
    let block = match syn::parse_str::<syn::Block>(&format!("{{\n{preamble_src}\n}}")) {
        Ok(b) => b,
        Err(err) => {
            violations.push(format!("{label}: failed to parse preamble via `syn`: {err}"));
            return violations;
        }
    };

    let mut decls: Vec<BindingDecl> = Vec::new();
    let mut prior_names: HashSet<String> = HashSet::new();
    let mut stmt_counts: Vec<HashMap<String, usize>> = Vec::new();

    for (idx, stmt) in block.stmts.iter().enumerate() {
        let mut counts = HashMap::new();
        match stmt {
            syn::Stmt::Local(local) => {
                let mut names = Vec::new();
                collect_pat_bindings(&local.pat, &mut names);
                let (is_hook, is_derived) = if let Some(init) = &local.init {
                    let hook = expr_contains_hook_call(&init.expr);
                    let mut init_idents = HashSet::new();
                    collect_expr_idents(&init.expr, &mut init_idents);
                    let derived = init_idents.iter().any(|k| prior_names.contains(k));
                    for id in init_idents {
                        *counts.entry(id).or_default() += 1;
                    }
                    (hook, derived)
                } else {
                    (false, false)
                };
                for (name, is_mut) in names {
                    decls.push(BindingDecl {
                        name: name.clone(),
                        is_mut,
                        is_const: false,
                        is_hook,
                        is_derived,
                        stmt_index: idx,
                    });
                    prior_names.insert(name);
                }
            }
            syn::Stmt::Item(syn::Item::Const(ic)) => {
                let mut init_idents = HashSet::new();
                collect_expr_idents(&ic.expr, &mut init_idents);
                for id in init_idents {
                    *counts.entry(id).or_default() += 1;
                }
                let name = ic.ident.to_string();
                decls.push(BindingDecl {
                    name: name.clone(),
                    is_mut: false,
                    is_const: true,
                    is_hook: false,
                    is_derived: false,
                    stmt_index: idx,
                });
                prior_names.insert(name);
            }
            _ => {}
        }
        stmt_counts.push(counts);
    }

    let mut rsx_counts = HashMap::new();
    let mut mutated = HashSet::new();
    let mut leaks = Vec::new();
    let mut for_viols = Vec::new();
    scan_tokens(&tokenize(rsx_src), &mut rsx_counts, &mut mutated, &mut leaks, &mut for_viols);
    stmt_counts.push(rsx_counts);

    let mut pre_counts = HashMap::new();
    scan_tokens(&tokenize(preamble_src), &mut pre_counts, &mut mutated, &mut leaks, &mut for_viols);

    let local_state = prior_names.contains("state");
    let local_ctx = prior_names.contains("ctx");
    for leak in &leaks {
        if (leak.contains("state.") && local_state) || (leak.contains("ctx.") && local_ctx) {
            continue;
        }
        violations.push(format!("{label}: leaked workbench identifier {leak} in codegen"));
    }
    for fv in &for_viols {
        violations.push(format!("{label}: {fv}"));
    }

    for decl in &decls {
        if decl.name.starts_with('_') {
            continue;
        }
        let uses: usize = stmt_counts
            .iter()
            .skip(decl.stmt_index + 1)
            .map(|c| c.get(&decl.name).copied().unwrap_or(0))
            .sum();
        if uses == 0 {
            let kind = if decl.is_const { "const" } else { "let" };
            violations.push(format!("{label}: unused preamble `{kind}` binding `{}`", decl.name));
            continue;
        }
        if decl.is_mut && !mutated.contains(&decl.name) {
            violations.push(format!(
                "{label}: unused `mut` on preamble binding `let mut {}`",
                decl.name
            ));
        }
        if !decl.is_const && !decl.is_hook && !decl.is_derived && uses == 1 && !allow_preamble_let {
            violations.push(format!(
                "{label}: single-use non-hook preamble `let {}` (inline into RSX prop or add `// [ALLOW-PREAMBLE-LET]`)",
                decl.name
            ));
        }
    }

    violations
}

fn check_non_control_fields_in_story_source(rel_path: &str, src: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let Ok(file) = syn::parse_file(src) else { return violations; };
    let mut non_control_fields: HashMap<String, HashSet<String>> = HashMap::new();
    for item in &file.items {
        let syn::Item::Struct(st) = item else { continue; };
        let is_controls = st.attrs.iter().any(|a| {
            a.path().is_ident("derive")
                && matches!(&a.meta, syn::Meta::List(ml) if ml.tokens.to_string().contains("StoryControls"))
        });
        if !is_controls { continue; }
        let fields: HashSet<String> = st.fields.iter()
            .filter(|f| !f.attrs.iter().any(|a| {
                a.path().is_ident("story")
                    && matches!(&a.meta, syn::Meta::List(ml) if ml.tokens.to_string().contains("control"))
            }))
            .filter_map(|f| f.ident.as_ref().map(ToString::to_string))
            .collect();
        if !fields.is_empty() { non_control_fields.insert(st.ident.to_string(), fields); }
    }
    let mut cursor = 0usize;
    while let Some(pos) = src[cursor..].find("story_rsx!") {
        let Some(open_rel) = src[cursor + pos..].find('{') else { break };
        let open_idx = cursor + pos + open_rel;
        let Some(close_idx) = find_matching_brace(src, open_idx) else { break };
        let body = &src[open_idx + 1..close_idx];
        cursor = close_idx + 1;
        let Some(fields) = non_control_fields.iter()
            .find(|(name, _)| body.contains(&format!("&{name}")))
            .map(|(_, f)| f)
        else { continue; };
        let Some(rsx_pos) = body.find("rsx:") else { continue };
        let Some(rsx_open_rel) = body[rsx_pos..].find('{') else { continue };
        let rsx_open = rsx_pos + rsx_open_rel;
        let Some(rsx_close) = find_matching_brace(body, rsx_open) else { continue };
        scan_rsx_for_non_control_leaks(rel_path, &tokenize(&body[rsx_open + 1..rsx_close]), fields, &mut violations);
    }
    violations
}

fn find_matching_brace(src: &str, open_idx: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = open_idx + 1;
    let mut depth = 1usize;
    while i < len {
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' { i += 1; }
            continue;
        }
        if bytes[i] == b'"' {
            skip_quoted(src, bytes, &mut i);
            continue;
        }
        if bytes[i] == b'{' { depth += 1; }
        else if bytes[i] == b'}' {
            depth -= 1;
            if depth == 0 { return Some(i); }
        }
        i += 1;
    }
    None
}

fn is_story_stage_attr(trees: &[Tok], idx: usize) -> Option<usize> {
    if matches!(trees.get(idx), Some(Tok::Punct('#', _)))
        && let Some(Tok::Group('[', inner)) = trees.get(idx + 1)
    {
        let has_story = inner.iter().any(|t| matches!(t, Tok::Ident(s) if s == "story"));
        let has_stage = inner.iter().any(|t| match t {
            Tok::Ident(s) if s == "stage" => true,
            Tok::Group('(', args) => args.iter().any(|a| matches!(a, Tok::Ident(s) if s == "stage")),
            _ => false,
        });
        if has_story && has_stage {
            return Some(idx + 2);
        }
    }
    None
}

fn scan_rsx_for_non_control_leaks(
    rel_path: &str,
    trees: &[Tok],
    non_control_fields: &HashSet<String>,
    violations: &mut Vec<String>,
) {
    let len = trees.len();
    let mut i = 0;
    while i < len {
        if let Some(after_attr) = is_story_stage_attr(trees, i) {
            let mut j = after_attr;
            while j < len {
                match &trees[j] {
                    Tok::Group('{', _) => {
                        j += 1;
                        while j < len && matches!(&trees[j], Tok::Ident(id) if id == "else") {
                            j += 1;
                            while j < len {
                                if matches!(&trees[j], Tok::Group('{', _)) { j += 1; break; }
                                j += 1;
                            }
                        }
                        break;
                    }
                    Tok::Punct(',', _) => { j += 1; break; }
                    _ => j += 1,
                }
            }
            i = j;
            continue;
        }
        if let Tok::Ident(id) = &trees[i] && id == "if" {
            for j in i + 1..len {
                if matches!(&trees[j], Tok::Group('{', _)) { break; }
                if let Tok::Ident(st) = &trees[j] && st == "state"
                    && matches!(trees.get(j + 1), Some(Tok::Punct('.', _)))
                    && let Some(Tok::Ident(field)) = trees.get(j + 2)
                    && non_control_fields.contains(field)
                {
                    violations.push(format!("{rel_path}: non-control StoryControls field `state.{field}` used in non-`#[story(stage)]` `if` block"));
                }
            }
        }
        if let Tok::Str(val) = &trees[i] {
            for field in non_control_fields {
                if val.contains(&format!("{{state.{field}")) {
                    violations.push(format!("{rel_path}: non-control StoryControls field `state.{field}` interpolated in non-`#[story(stage)]` text"));
                }
            }
        }
        if let Tok::Group('{', inner) = &trees[i] {
            scan_rsx_for_non_control_leaks(rel_path, inner, non_control_fields, violations);
        }
        i += 1;
    }
}

#[test]
fn guard12_codegen_liveness_hygiene_and_no_workbench_leaks() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut violations = Vec::new();

    let mut story_files = Vec::new();
    collect_rs_files(
        &manifest_dir.join("src").join("stories"),
        Some("snippets"),
        &mut story_files,
    );
    story_files.sort();
    let mut allow_preamble_let_files: HashSet<String> = HashSet::new();
    for path in &story_files {
        let rel = path.strip_prefix(manifest_dir).unwrap_or(path).display().to_string();
        let src = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        if src.contains("[ALLOW-PREAMBLE-LET]") {
            allow_preamble_let_files.insert(rel.clone());
        }
        violations.extend(check_non_control_fields_in_story_source(&rel, &src));
    }

    for entry in all_stories() {
        let meta = entry.meta();
        let allow_preamble = allow_preamble_let_files.iter().any(|rel| meta.source_file.ends_with(rel));
        let ctx = StoryContext::headless(entry.instantiate());
        for (mode, code) in [
            ("headless", ctx.render_codegen(None, false)),
            ("styled", ctx.render_styled_codegen(None, false)),
        ] {
            violations.extend(check_rendered_codegen(&format!("{} ({mode} codegen)", meta.slug), &code, allow_preamble));
        }
    }

    assert!(violations.is_empty(), "Guard 12 codegen liveness/hygiene violations ({}):\n{}", violations.len(), violations.join("\n"));
}

#[test]
fn guard12_self_tests() {
    let bad = r#"
        use monoxus::Calendar;

        let unused_var = 42;
        let mut never_mutated = use_signal(|| 0);
        let single_use = Calendar::Date::from_ymd_clamped(2026, 5, 14);

        rsx! {
            div {
                Calendar { default_value: single_use, "{never_mutated()}" }
                if state.invalid_reason != "valid" {
                    p { "{state.invalid_reason}" }
                }
                for (label, dead_val) in items {
                    span { "{label}" }
                }
            }
        }
    "#;
    let hits = check_rendered_codegen("synthetic", bad, false);
    assert!(hits.iter().any(|h| h.contains("unused preamble `let` binding `unused_var`")), "{hits:?}");
    assert!(hits.iter().any(|h| h.contains("unused `mut` on preamble binding `let mut never_mutated`")), "{hits:?}");
    assert!(hits.iter().any(|h| h.contains("single-use non-hook preamble `let single_use`")), "{hits:?}");
    assert!(hits.iter().any(|h| h.contains("`state.invalid_reason`")), "{hits:?}");
    assert!(hits.iter().any(|h| h.contains("unused `for` loop binding `dead_val`")), "{hits:?}");

    let good = r#"
        use monoxus::{Button, Calendar};

        const LABELS: [&str; 2] = ["A", "B"];
        let base_date = Calendar::Date::from_ymd_clamped(2026, 5, 14);
        let mut selected = use_signal(|| Some(base_date));
        let presets = [("Today", base_date), ("Tomorrow", base_date.add_days(1))];

        rsx! {
            Calendar {
                value: selected(),
                on_value_change: move |next| selected.set(next),
            }
            for (label, target_date) in presets {
                Button {
                    on_click: move |_| selected.set(Some(target_date)),
                    "{label}"
                }
            }
            for item in LABELS {
                span { "{item}" }
            }
        }
    "#;
    let good_hits = check_rendered_codegen("synthetic-good", good, false);
    assert!(good_hits.is_empty(), "expected 0 hits, got: {good_hits:?}");
}
