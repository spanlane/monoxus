use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use monoxus_site::api_schema::{all_component_docs, component_to_markdown, part_display_name};
use monoxus_site::docs_data::{
    HIGHLIGHTED_CSS_TOKENS, all_markdown_docs, find_markdown_doc, highlighted_anatomy,
    highlighted_demo, prev_next_nav, search_docs, sidebar_groups,
};
use syn::{Fields, FnArg, Item, Pat, Type, UseTree};

fn monoxus_root_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("locate monoxus root ..")
}

fn monoxus_src_dir() -> PathBuf {
    monoxus_root_dir().join("src")
}

fn find_module_source_dir(monoxus_root: &Path, subdir: &str) -> PathBuf {
    let crates_dir = monoxus_root.join("crates");
    if let Ok(entries) = fs::read_dir(&crates_dir) {
        let mut dom_crates: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_dir()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("monoxus-dom-"))
            })
            .collect();
        dom_crates.sort();
        for crate_dir in dom_crates {
            let candidate = crate_dir.join("src").join(subdir);
            if candidate.exists() {
                return candidate;
            }
        }
    }
    monoxus_root.join("src").join(subdir)
}

fn collect_rs_files(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_file() {
        if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path.to_path_buf());
        }
        return;
    }
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            collect_rs_files(&entry.path(), out);
        }
    }
}

fn has_component_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        let path = attr.path();
        path.is_ident("component")
            || (path.segments.len() == 2
                && path.segments[0].ident == "dioxus"
                && path.segments[1].ident == "component")
    })
}

fn is_excluded_component_fn(slug: &str, fn_name: &str) -> bool {
    slug == "dialog" && matches!(fn_name, "AlertDialogAction" | "AlertDialogCancel")
}

const UNIVERSAL_PROPS: &[&str] = &[
    "id",
    "class",
    "style",
    "attributes",
    "on_mounted",
    "child",
    "agent",
    "children",
    "on_click",
    "on_key_down",
    "on_blur",
    "on_focus",
    "on_focus_out",
    "on_mouse_down",
    "on_mouse_enter",
    "on_mouse_leave",
    "on_pointer_move",
    "on_pointer_leave",
    "on_input",
    "on_change",
    "on_scroll",
    "aria_label",
    "aria_labelledby",
    "aria_describedby",
    "aria_valuetext",
    "aria_controls",
    "role",
    "tabindex",
    "alt",
    "crossorigin",
    "referrerpolicy",
    "target",
    "rel",
    "download",
    "placeholder",
    "form",
    "href",
    "r#type",
];

const SHARED_CALENDAR_PARTS: &[&str] = &[
    "CalendarHeader",
    "CalendarHeading",
    "CalendarPrevButton",
    "CalendarNextButton",
    "CalendarMonthSelect",
    "CalendarYearSelect",
    "CalendarGrid",
    "CalendarGridHead",
    "CalendarGridBody",
    "CalendarGridRow",
    "CalendarHeadCell",
];

fn import_parts_from(
    monoxus_root: &Path,
    subdir: &str,
    names: &[&str],
    parsed: &mut ParsedComponentSource,
) {
    let mut files = Vec::new();
    let dir = find_module_source_dir(monoxus_root, subdir);
    collect_rs_files(&dir, &mut files);
    let source = collect_component_props(&files);
    for name in names {
        if let Some(props) = source.pub_fns.get(*name) {
            parsed.pub_fns.insert((*name).to_string(), props.clone());
            parsed.component_fns.insert((*name).to_string());
        }
    }
}

fn augment_reexported_parts(slug: &str, monoxus_root: &Path, parsed: &mut ParsedComponentSource) {
    match slug {
        "alert-dialog" => {
            import_parts_from(
                monoxus_root,
                "dialog",
                &[
                    "AlertDialogAction",
                    "AlertDialogCancel",
                    "DialogTrigger",
                    "DialogPortal",
                    "DialogOverlay",
                    "DialogContent",
                    "DialogTitle",
                    "DialogDescription",
                ],
                parsed,
            );
        }
        "range-calendar" => {
            import_parts_from(monoxus_root, "calendar", SHARED_CALENDAR_PARTS, parsed);
        }
        "date-picker" => {
            import_parts_from(
                monoxus_root,
                "popover",
                &["PopoverPortal", "PopoverArrow", "PopoverClose"],
                parsed,
            );
            import_parts_from(
                monoxus_root,
                "date_field",
                &["DateFieldLabel", "DateFieldInput", "DateFieldSegment"],
                parsed,
            );
            import_parts_from(monoxus_root, "calendar", SHARED_CALENDAR_PARTS, parsed);
            import_parts_from(
                monoxus_root,
                "calendar",
                &["CalendarCell", "CalendarDay"],
                parsed,
            );
        }
        "date-range-picker" => {
            import_parts_from(
                monoxus_root,
                "popover",
                &["PopoverPortal", "PopoverArrow", "PopoverClose"],
                parsed,
            );
            import_parts_from(
                monoxus_root,
                "date_range_field",
                &["DateRangeFieldLabel", "DateRangeFieldInput"],
                parsed,
            );
            import_parts_from(monoxus_root, "date_field", &["DateFieldSegment"], parsed);
            import_parts_from(monoxus_root, "calendar", SHARED_CALENDAR_PARTS, parsed);
            import_parts_from(
                monoxus_root,
                "range_calendar",
                &["RangeCalendarCell", "RangeCalendarDay"],
                parsed,
            );
        }
        _ => {}
    }
    if let Some(prefix) = match slug {
        "context-menu" => Some("ContextMenu"),
        "dropdown-menu" => Some("DropdownMenu"),
        "menubar" => Some("Menubar"),
        _ => None,
    } {
        let mut menu_files = Vec::new();
        let menu_dir = find_module_source_dir(monoxus_root, "menu");
        collect_rs_files(&menu_dir, &mut menu_files);
        let menu_parsed = collect_component_props(&menu_files);
        for (orig_name, props) in &menu_parsed.pub_fns {
            if menu_parsed.component_fns.contains(orig_name) {
                if let Some(suffix) = orig_name.strip_prefix("Menu") {
                    let aliased = format!("{prefix}{suffix}");
                    parsed.pub_fns.insert(aliased.clone(), props.clone());
                    parsed.component_fns.insert(aliased);
                }
            }
        }
    }
}

fn extract_type_ident(ty: &Type) -> Option<String> {
    if let Type::Path(tp) = ty {
        tp.path.segments.last().map(|seg| seg.ident.to_string())
    } else {
        None
    }
}

struct ParsedComponentSource {
    pub_fns: HashMap<String, HashSet<String>>,
    component_fns: HashSet<String>,
}

fn collect_component_props(files: &[PathBuf]) -> ParsedComponentSource {
    let mut structs: HashMap<String, HashSet<String>> = HashMap::new();
    let mut fns: Vec<(String, Vec<(String, Option<String>)>)> = Vec::new();
    let mut component_fns: HashSet<String> = HashSet::new();

    for file_path in files {
        let src = fs::read_to_string(file_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file_path.display()));
        let parsed = syn::parse_file(&src)
            .unwrap_or_else(|e| panic!("failed to parse {}: {e}", file_path.display()));

        for item in parsed.items {
            match item {
                Item::Struct(s) => {
                    let mut fields = HashSet::new();
                    if let Fields::Named(named) = s.fields {
                        for field in named.named {
                            if let Some(ident) = field.ident {
                                fields.insert(ident.to_string());
                            }
                        }
                    }
                    structs.insert(s.ident.to_string(), fields);
                }
                Item::Fn(f) => {
                    if !matches!(f.vis, syn::Visibility::Public(_)) {
                        continue;
                    }
                    let fn_name = f.sig.ident.to_string();
                    if has_component_attr(&f.attrs) {
                        component_fns.insert(fn_name.clone());
                    }
                    let mut params = Vec::new();
                    for input in f.sig.inputs {
                        if let FnArg::Typed(pat_type) = input {
                            if let Pat::Ident(pat_ident) = *pat_type.pat {
                                let name = pat_ident.ident.to_string();
                                let ty_name = extract_type_ident(&pat_type.ty);
                                params.push((name, ty_name));
                            }
                        }
                    }
                    fns.push((fn_name, params));
                }
                _ => {}
            }
        }
    }

    let mut pub_fns = HashMap::new();
    for (fn_name, params) in fns {
        let props = if params.len() == 1 && params[0].0 == "props" {
            if let Some(ref struct_name) = params[0].1 {
                structs.get(struct_name).cloned().unwrap_or_default()
            } else {
                HashSet::new()
            }
        } else {
            params.into_iter().map(|(name, _)| name).collect()
        };
        pub_fns.insert(fn_name, props);
    }
    ParsedComponentSource {
        pub_fns,
        component_fns,
    }
}

#[test]
fn api_schema_matches_monoxus_source() {
    let monoxus_root = monoxus_root_dir();
    let docs = all_component_docs();
    assert_eq!(
        docs.len(),
        48,
        "expected all 48 public monoxus primitives to be documented in api_schema"
    );

    let mut all_undocumented_parts = Vec::new();
    let mut all_undocumented_props = Vec::new();
    let mut all_universal_noise = Vec::new();

    for comp in docs {
        let rel = comp.source_path;
        let target = if rel.ends_with("/mod.rs") {
            monoxus_root.join(Path::new(rel).parent().expect("mod.rs parent dir"))
        } else {
            monoxus_root.join(rel)
        };
        assert!(
            target.exists(),
            "expected monoxus source path for `{}` to exist: {}",
            comp.slug,
            target.display()
        );

        let mut rs_files = Vec::new();
        collect_rs_files(&target, &mut rs_files);
        let core_mod = monoxus_root
            .join("crates/monoxus-core/src")
            .join(format!("{}.rs", comp.slug.replace('-', "_")));
        if core_mod.is_file() {
            rs_files.push(core_mod);
        }
        rs_files.sort();
        rs_files.dedup();

        let mut parsed = collect_component_props(&rs_files);
        augment_reexported_parts(comp.slug, &monoxus_root, &mut parsed);
        let mut documented_parts = HashSet::new();

        for part in comp.parts {
            documented_parts.insert(part.name);

            let actual_props = parsed.pub_fns.get(part.name).unwrap_or_else(|| {
                panic!(
                    "documented part `{}` in `{}` was not found as a `pub fn` in {}",
                    part.name,
                    comp.slug,
                    target.display()
                )
            });

            let mut documented_props = HashSet::new();
            for prop in part.props {
                assert!(
                    actual_props.contains(prop.name),
                    "documented prop `{}` on `{}` (`{}`) does not exist in monoxus source; found: {:?}",
                    prop.name,
                    part.name,
                    comp.slug,
                    actual_props
                );
                let is_pure_universal_noise = matches!(
                    prop.name,
                    "class" | "style" | "attributes" | "on_mounted" | "agent" | "children"
                ) || (prop.name == "child"
                    && prop.type_simple == "Callback<Vec<Attribute>, Element>");
                if is_pure_universal_noise {
                    all_universal_noise.push(format!(
                        "`{}`.`{}` (`{}`): pure universal boilerplate must not be listed in PartDoc.props",
                        part.name, prop.name, comp.slug
                    ));
                }
                documented_props.insert(prop.name);
            }

            let mut undocumented: Vec<String> = actual_props
                .iter()
                .filter(|prop| !UNIVERSAL_PROPS.contains(&prop.as_str()))
                .filter(|prop| !documented_props.contains(prop.as_str()))
                .cloned()
                .collect();
            undocumented.sort();
            if !undocumented.is_empty() {
                all_undocumented_props
                    .push(format!("`{}` (`{}`): {:?}", part.name, comp.slug, undocumented));
            }
        }

        let mut undocumented_parts: Vec<String> = parsed
            .component_fns
            .iter()
            .filter(|name| !is_excluded_component_fn(comp.slug, name))
            .filter(|name| !documented_parts.contains(name.as_str()))
            .cloned()
            .collect();
        undocumented_parts.sort();
        if !undocumented_parts.is_empty() {
            all_undocumented_parts.push(format!("`{}`: {:?}", comp.slug, undocumented_parts));
        }

        let md = component_to_markdown(comp, "");
        assert!(md.contains(comp.title));
        for part in comp.parts {
            let display = part_display_name(comp, part);
            assert!(
                md.contains(&format!("### {display}\n")),
                "markdown for `{}` missing display heading `### {display}`",
                comp.slug
            );
        }
    }

    assert!(
        all_undocumented_parts.is_empty(),
        "undocumented public #[component] functions found:\n{}",
        all_undocumented_parts.join("\n")
    );
    assert!(
        all_undocumented_props.is_empty(),
        "undocumented public props found:\n{}",
        all_undocumented_props.join("\n")
    );
    assert!(
        all_universal_noise.is_empty(),
        "universal boilerplate props found in PartDoc.props:\n{}",
        all_universal_noise.join("\n")
    );
}

#[test]
fn public_llms_and_search_index_exist_and_non_empty() {
    let public_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("public");

    let llms = fs::read_to_string(public_dir.join("llms.txt"))
        .expect("public/llms.txt should be generated by build.rs");
    assert!(!llms.trim().is_empty(), "public/llms.txt must not be empty");
    for comp in all_component_docs() {
        assert!(
            llms.contains(comp.title),
            "public/llms.txt missing component {}",
            comp.title
        );
    }

    let search_json = fs::read_to_string(public_dir.join("search-index.json"))
        .expect("public/search-index.json should be generated by build.rs");
    assert!(
        !search_json.trim().is_empty(),
        "public/search-index.json must not be empty"
    );
    assert!(search_json.starts_with('['));

    for doc in all_markdown_docs() {
        let static_md = public_dir
            .join("docs")
            .join(doc.section)
            .join(format!("{}.md", doc.slug));
        assert!(
            static_md.exists(),
            "expected static markdown file at {}",
            static_md.display()
        );
    }

    for comp in all_component_docs() {
        let static_md = public_dir
            .join("docs")
            .join("components")
            .join(format!("{}.md", comp.slug));
        assert!(
            static_md.exists(),
            "expected component static markdown file at {}",
            static_md.display()
        );
    }
}

#[test]
fn docs_data_navigation_search_and_highlighting_work() {
    assert_eq!(all_markdown_docs().len(), 5);
    assert!(find_markdown_doc("overview", "introduction").is_some());
    assert!(find_markdown_doc("overview", "getting-started").is_some());
    assert!(find_markdown_doc("guides", "styling").is_some());
    assert_eq!(sidebar_groups().len(), 3);
    assert_eq!(sidebar_groups()[2].items.len(), all_component_docs().len());

    let (prev, next) = prev_next_nav("/docs/overview/getting-started");
    assert_eq!(prev.map(|i| i.path), Some("/docs/overview/introduction"));
    assert_eq!(next.map(|i| i.path), Some("/docs/overview/accessibility"));

    let results = search_docs("dialog");
    assert!(!results.is_empty());
    assert_eq!(results[0].title, "Dialog");

    for comp in all_component_docs() {
        let anatomy_html = highlighted_anatomy(comp.slug);
        assert!(
            anatomy_html.contains("hl-kw") && anatomy_html.contains("hl-ty"),
            "pre-highlighted anatomy for `{}` missing highlight spans",
            comp.slug
        );
        let demo_html = highlighted_demo(comp.slug);
        assert!(
            demo_html.contains("hl-kw") && demo_html.contains("hl-ty"),
            "pre-highlighted demo for `{}` missing highlight spans",
            comp.slug
        );
    }

    assert!(
        HIGHLIGHTED_CSS_TOKENS.contains("hl-attr") && HIGHLIGHTED_CSS_TOKENS.contains("hl-ty"),
        "pre-highlighted CSS tokens snippet should use CSS highlight rules"
    );
}

fn collect_use_leaf_idents(tree: &UseTree, out: &mut HashSet<String>) {
    match tree {
        UseTree::Path(p) => collect_use_leaf_idents(&p.tree, out),
        UseTree::Name(n) => {
            out.insert(n.ident.to_string());
        }
        UseTree::Rename(r) => {
            out.insert(r.rename.to_string());
        }
        UseTree::Group(g) => {
            for item in &g.items {
                collect_use_leaf_idents(item, out);
            }
        }
        UseTree::Glob(_) => {}
    }
}

#[test]
fn part_display_names_match_monoxus_namespaces() {
    let namespaces_path = monoxus_src_dir().join("namespaces.rs");
    let src = fs::read_to_string(&namespaces_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", namespaces_path.display()));
    let parsed = syn::parse_file(&src)
        .unwrap_or_else(|e| panic!("failed to parse {}: {e}", namespaces_path.display()));

    let mut atomic_exports: HashSet<String> = HashSet::new();
    let mut namespace_parts: HashMap<String, HashSet<String>> = HashMap::new();

    for item in parsed.items {
        match item {
            Item::Use(u) if matches!(u.vis, syn::Visibility::Public(_)) => {
                collect_use_leaf_idents(&u.tree, &mut atomic_exports);
            }
            Item::Mod(m) if matches!(m.vis, syn::Visibility::Public(_)) => {
                let mut exports = HashSet::new();
                if let Some((_, items)) = m.content {
                    for inner in items {
                        if let Item::Use(u) = inner {
                            if matches!(u.vis, syn::Visibility::Public(_)) {
                                collect_use_leaf_idents(&u.tree, &mut exports);
                            }
                        }
                    }
                }
                let parts: HashSet<String> = exports
                    .into_iter()
                    .filter(|name| !name.ends_with("Props"))
                    .collect();
                namespace_parts.insert(m.ident.to_string(), parts);
            }
            _ => {}
        }
    }

    let expected_part_counts: &[(&str, usize)] = &[
        ("alert-dialog", 9),
        ("range-calendar", 14),
        ("date-picker", 24),
        ("date-range-picker", 24),
    ];
    let required_keyboard_slugs: &[&str] =
        &["button", "collapsible", "switch", "toggle", "scroll-area"];

    for comp in all_component_docs() {
        if let Some((_, expected_len)) = expected_part_counts.iter().find(|(s, _)| *s == comp.slug)
        {
            assert_eq!(
                comp.parts.len(),
                *expected_len,
                "expected `{}` to document all {} parts (including re-exports), found {}",
                comp.slug,
                expected_len,
                comp.parts.len()
            );
        }
        if required_keyboard_slugs.contains(&comp.slug) {
            assert!(
                !comp.keyboard.is_empty(),
                "expected `{}` to have a non-empty keyboard interactions table",
                comp.slug
            );
        }
        for part in comp.parts {
            let display = part_display_name(comp, part);
            if let Some((ns, short_part)) = display.split_once("::") {
                let Some(parts) = namespace_parts.get(ns) else {
                    panic!(
                        "part_display_name(`{}`, `{}`) produced unknown namespace `{ns}` not in namespaces.rs",
                        comp.slug, part.name
                    );
                };
                assert!(
                    parts.contains(short_part),
                    "part_display_name(`{}`, `{}`) produced `{display}`, but `{short_part}` is not exported by `monoxus::{ns}` (found: {:?})",
                    comp.slug,
                    part.name,
                    parts
                );
            } else {
                assert!(
                    atomic_exports.contains(&display),
                    "part_display_name(`{}`, `{}`) produced atomic `{display}` not re-exported at monoxus root (found: {:?})",
                    comp.slug,
                    part.name,
                    atomic_exports
                );
            }
        }
    }
}

#[test]
fn site_version_badge_tracks_parent_monoxus_cargo_version() {
    let parent_manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Cargo.toml");
    let raw = fs::read_to_string(&parent_manifest).expect("read ../Cargo.toml");
    let mut in_package = false;
    let mut expected = None;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_package = trimmed == "[package]";
            continue;
        }
        if in_package && trimmed.starts_with("version") {
            if let Some((_, val)) = trimmed.split_once('=') {
                expected = Some(val.split('#').next().unwrap_or("").trim().trim_matches('"').to_string());
                break;
            }
        }
    }
    let expected = expected.expect("parent Cargo.toml [package].version");
    assert_eq!(monoxus_site::docs_data::MONOXUS_VERSION, expected);
    assert_eq!(
        monoxus_site::docs_data::MONOXUS_VERSION_TAG,
        format!("v{expected}")
    );
}
