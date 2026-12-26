use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use monoxus_site::api_schema::{
    all_component_docs, component_to_markdown, lookup_type_definition, part_display_name,
};
use monoxus_site::api_tables::{format_collapsed_type, format_expanded_type};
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

fn is_excluded_component_fn(_slug: &str, _fn_name: &str) -> bool {
    false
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
                    "DialogTrigger",
                    "DialogPortal",
                    "DialogBackdrop",
                    "DialogViewport",
                    "DialogPopup",
                    "DialogTitle",
                    "DialogDescription",
                    "DialogClose",
                ],
                parsed,
            );
        }
        "range-calendar" => {
            import_parts_from(monoxus_root, "calendar", SHARED_CALENDAR_PARTS, parsed);
        }
        "date-range-field" => {
            import_parts_from(monoxus_root, "date_field", &["DateFieldSegment"], parsed);
        }
        "time-range-field" => {
            import_parts_from(monoxus_root, "time_field", &["TimeFieldSegment"], parsed);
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
    if let Some((subdir, prefix)) = match slug {
        "context-menu" => Some(("context_menu", "ContextMenu")),
        _ => None,
    } {
        let components_mod = find_module_source_dir(monoxus_root, subdir)
            .join("components")
            .join("mod.rs");
        let mod_src = fs::read_to_string(&components_mod)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", components_mod.display()));
        let mod_ast = syn::parse_file(&mod_src)
            .unwrap_or_else(|e| panic!("failed to parse {}: {e}", components_mod.display()));
        let mut exported_aliases = HashSet::new();
        for item in mod_ast.items {
            if let Item::Use(u) = item
                && matches!(u.vis, syn::Visibility::Public(_))
            {
                collect_use_leaf_idents(&u.tree, &mut exported_aliases);
            }
        }

        let mut menu_files = Vec::new();
        let menu_dir = find_module_source_dir(monoxus_root, "menu");
        collect_rs_files(&menu_dir, &mut menu_files);
        let menu_parsed = collect_component_props(&menu_files);
        for (orig_name, props) in &menu_parsed.pub_fns {
            if menu_parsed.component_fns.contains(orig_name)
                && let Some(suffix) = orig_name.strip_prefix("Menu")
            {
                let aliased = format!("{prefix}{suffix}");
                if exported_aliases.contains(&aliased) && !parsed.pub_fns.contains_key(&aliased) {
                    parsed.pub_fns.insert(aliased.clone(), props.clone());
                    parsed.component_fns.insert(aliased);
                }
            }
        }
    }
}

const OPTIONAL_WRAPPER_TYPES: &[&str] = &[
    "OptionalResizableSize",
    "OptionalSliderValue",
    "OptionalCheckedState",
    "OptionalOverflowEdgeThreshold",
    "OptionalRatingGroupAriaValuetext",
    "OptionalDateValue",
    "OptionalTimeValue",
    "OptionalDateValueRange",
    "OptionalAsyncButtonAction",
    "OptionalOtpFieldPattern",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PropOptionKind {
    SingleOption,
    NestedOption,
    OptionalWrapper,
    Plain,
}

#[derive(Clone, Debug)]
struct SourcePropMeta {
    kind: PropOptionKind,
    has_default: bool,
    has_into: bool,
    is_extends: bool,
    has_bang_optional: bool,
}

fn option_inner_type(ty: &Type) -> Option<&Type> {
    match ty {
        Type::Group(g) => option_inner_type(&g.elem),
        Type::Path(tp) => {
            let seg = tp.path.segments.last()?;
            if seg.ident != "Option" {
                return None;
            }
            if let syn::PathArguments::AngleBracketed(args) = &seg.arguments {
                args.args.iter().find_map(|arg| {
                    if let syn::GenericArgument::Type(inner) = arg {
                        Some(inner)
                    } else {
                        None
                    }
                })
            } else {
                None
            }
        }
        _ => None,
    }
}

fn classify_prop_type(ty: &Type) -> PropOptionKind {
    if let Some(inner) = option_inner_type(ty) {
        if option_inner_type(inner).is_some() {
            PropOptionKind::NestedOption
        } else {
            PropOptionKind::SingleOption
        }
    } else if extract_type_ident(ty)
        .as_deref()
        .is_some_and(|ident| OPTIONAL_WRAPPER_TYPES.contains(&ident))
    {
        PropOptionKind::OptionalWrapper
    } else {
        PropOptionKind::Plain
    }
}

fn parse_source_prop_meta(ty: &Type, attrs: &[syn::Attribute]) -> SourcePropMeta {
    let mut has_default = false;
    let mut has_into = false;
    let mut is_extends = false;
    let mut has_bang_optional = false;

    for attr in attrs {
        if !attr.path().is_ident("props") {
            continue;
        }
        let syn::Meta::List(list) = &attr.meta else {
            continue;
        };
        let raw = list.tokens.to_string();
        let mut segments = Vec::new();
        let mut start = 0usize;
        let mut depth = 0usize;
        for (idx, ch) in raw.char_indices() {
            match ch {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    segments.push(raw[start..idx].trim());
                    start = idx + 1;
                }
                _ => {}
            }
        }
        segments.push(raw[start..].trim());
        for seg in segments {
            let compact: String = seg.chars().filter(|c| !c.is_whitespace()).collect();
            if compact == "!optional" {
                has_bang_optional = true;
            } else {
                let first = seg
                    .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .next()
                    .unwrap_or("");
                match first {
                    "default" | "optional" => has_default = true,
                    "into" => has_into = true,
                    "extends" => is_extends = true,
                    _ => {}
                }
            }
        }
    }

    SourcePropMeta {
        kind: classify_prop_type(ty),
        has_default,
        has_into,
        is_extends,
        has_bang_optional,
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
    pub_fns: HashMap<String, HashMap<String, SourcePropMeta>>,
    component_fns: HashSet<String>,
}

type FnParamList = Vec<(String, Option<String>, SourcePropMeta)>;

fn collect_component_props(files: &[PathBuf]) -> ParsedComponentSource {
    let mut structs: HashMap<String, HashMap<String, SourcePropMeta>> = HashMap::new();
    let mut fns: Vec<(String, FnParamList)> = Vec::new();
    let mut component_fns: HashSet<String> = HashSet::new();

    for file_path in files {
        let src = fs::read_to_string(file_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file_path.display()));
        let parsed = syn::parse_file(&src)
            .unwrap_or_else(|e| panic!("failed to parse {}: {e}", file_path.display()));

        for item in parsed.items {
            match item {
                Item::Struct(s) => {
                    let mut fields = HashMap::new();
                    if let Fields::Named(named) = s.fields {
                        for field in named.named {
                            if let Some(ident) = field.ident {
                                let meta = parse_source_prop_meta(&field.ty, &field.attrs);
                                fields.insert(ident.to_string(), meta);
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
                        if let FnArg::Typed(pat_type) = input
                            && let Pat::Ident(pat_ident) = *pat_type.pat
                        {
                            let name = pat_ident.ident.to_string();
                            let ty_name = extract_type_ident(&pat_type.ty);
                            let meta = parse_source_prop_meta(&pat_type.ty, &pat_type.attrs);
                            params.push((name, ty_name, meta));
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
                HashMap::new()
            }
        } else {
            params
                .into_iter()
                .map(|(name, _, meta)| (name, meta))
                .collect()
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
    let mut all_prop_meta_violations = Vec::new();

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

            for (prop_name, meta) in actual_props {
                if meta.has_bang_optional {
                    all_prop_meta_violations.push(format!(
                        "`{}`.`{}` (`{}`): `#[props(!optional)]` is forbidden on public props",
                        part.name, prop_name, comp.slug
                    ));
                }
            }

            let mut documented_props = HashSet::new();
            for prop in part.props {
                let meta = actual_props.get(prop.name).unwrap_or_else(|| {
                    let mut keys: Vec<&String> = actual_props.keys().collect();
                    keys.sort();
                    panic!(
                        "documented prop `{}` on `{}` (`{}`) does not exist in monoxus source; found: {:?}",
                        prop.name, part.name, comp.slug, keys
                    );
                });
                match meta.kind {
                    PropOptionKind::NestedOption => {
                        if !prop.type_full.starts_with("Option<Option<")
                            || !prop.type_simple.starts_with("Option<")
                            || prop.required
                        {
                            all_prop_meta_violations.push(format!(
                                "`{}`.`{}` (`{}`): NestedOption source prop must have `type_full` starting with `Option<Option<`, `type_simple` starting with `Option<`, and `required: false` (got type_simple=`{}`, type_full=`{}`, required={})",
                                part.name,
                                prop.name,
                                comp.slug,
                                prop.type_simple,
                                prop.type_full,
                                prop.required
                            ));
                        }
                    }
                    PropOptionKind::SingleOption => {
                        if !prop.type_full.starts_with("Option<")
                            || prop.type_full.starts_with("Option<Option<")
                            || prop.type_simple.starts_with("Option<")
                            || prop.required
                        {
                            all_prop_meta_violations.push(format!(
                                "`{}`.`{}` (`{}`): SingleOption source prop must have single `Option<...>` `type_full`, unwrapped `type_simple`, and `required: false` (got type_simple=`{}`, type_full=`{}`, required={})",
                                part.name,
                                prop.name,
                                comp.slug,
                                prop.type_simple,
                                prop.type_full,
                                prop.required
                            ));
                        }
                    }
                    PropOptionKind::OptionalWrapper => {
                        if !(meta.has_default && meta.has_into) {
                            all_prop_meta_violations.push(format!(
                                "`{}`.`{}` (`{}`): OptionalWrapper source prop must carry `#[props(default, into)]`",
                                part.name, prop.name, comp.slug
                            ));
                        }
                        if !prop.type_full.starts_with("Option<")
                            || prop.type_full.starts_with("Option<Option<")
                            || prop.type_simple.starts_with("Option<")
                            || prop.required
                        {
                            all_prop_meta_violations.push(format!(
                                "`{}`.`{}` (`{}`): OptionalWrapper source prop must document single `Option<...>` `type_full`, unwrapped `type_simple`, and `required: false` (got type_simple=`{}`, type_full=`{}`, required={})",
                                part.name,
                                prop.name,
                                comp.slug,
                                prop.type_simple,
                                prop.type_full,
                                prop.required
                            ));
                        }
                    }
                    PropOptionKind::Plain => {
                        let expected_required =
                            !(meta.has_default || meta.is_extends || prop.name == "children");
                        if prop.type_full.starts_with("Option<")
                            || prop.required != expected_required
                        {
                            all_prop_meta_violations.push(format!(
                                "`{}`.`{}` (`{}`): Plain source prop must not start with `Option<` and must have `required == {}` (got type_full=`{}`, required={})",
                                part.name,
                                prop.name,
                                comp.slug,
                                expected_required,
                                prop.type_full,
                                prop.required
                            ));
                        }
                    }
                }
                if prop.type_full.starts_with("Option<")
                    && format_expanded_type(prop.type_full) == prop.type_full
                {
                    all_prop_meta_violations.push(format!(
                        "`{}`.`{}` (`{}`): `format_expanded_type` failed to expand `type_full` (unbalanced angle brackets): `{}`",
                        part.name, prop.name, comp.slug, prop.type_full
                    ));
                }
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
                .keys()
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
    assert!(
        all_prop_meta_violations.is_empty(),
        "source-to-schema prop metadata violations found:\n{}",
        all_prop_meta_violations.join("\n")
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

fn parse_monoxus_namespaces() -> (HashSet<String>, HashMap<String, HashSet<String>>) {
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
                        if let Item::Use(u) = inner
                            && matches!(u.vis, syn::Visibility::Public(_))
                        {
                            collect_use_leaf_idents(&u.tree, &mut exports);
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

    (atomic_exports, namespace_parts)
}

#[test]
fn part_display_names_match_monoxus_namespaces() {
    let (atomic_exports, namespace_parts) = parse_monoxus_namespaces();

    let expected_part_counts: &[(&str, usize)] = &[
        ("accordion", 5),
        ("carousel", 9),
        ("collapsible", 3),
        ("combobox", 27),
        ("command", 13),
        ("context-menu", 19),
        ("dialog", 9),
        ("alert-dialog", 9),
        ("menu", 20),
        ("menubar", 1),
        ("pagination", 4),
        ("popover", 12),
        ("preview-card", 8),
        ("rating-group", 2),
        ("resizable", 3),
        ("scroll-area", 6),
        ("select", 20),
        ("toast", 11),
        ("tooltip", 8),
        ("calendar", 15),
        ("range-calendar", 14),
        ("date-field", 4),
        ("time-field", 4),
        ("date-range-field", 4),
        ("time-range-field", 4),
        ("date-picker", 24),
        ("date-range-picker", 24),
    ];
    const NON_INTERACTIVE_KEYBOARD_ALLOWLIST: &[&str] = &[
        "accessible-icon",
        "aspect-ratio",
        "avatar",
        "field",
        "label",
        "meter",
        "progress",
        "separator",
        "visually-hidden",
    ];
    const BANNED_KEYBOARD_SHORTHANDS: &[&str] = &[
        "Esc", "Up", "Down", "Left", "Right", "Del", "PgUp", "PgDn", "Return",
    ];

    let all_docs = all_component_docs();
    for allowlisted in NON_INTERACTIVE_KEYBOARD_ALLOWLIST {
        assert!(
            all_docs.iter().any(|c| c.slug == *allowlisted),
            "NON_INTERACTIVE_KEYBOARD_ALLOWLIST contains unknown component slug `{allowlisted}`"
        );
    }

    for comp in all_docs {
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
        if NON_INTERACTIVE_KEYBOARD_ALLOWLIST.contains(&comp.slug) {
            assert!(
                comp.keyboard.is_empty(),
                "allowlisted non-interactive component `{}` unexpectedly defines {} keyboard interaction(s); remove it from NON_INTERACTIVE_KEYBOARD_ALLOWLIST if interactive",
                comp.slug,
                comp.keyboard.len()
            );
        } else {
            assert!(
                !comp.keyboard.is_empty(),
                "interactive component `{}` must define a non-empty keyboard interactions table (or be explicitly justified in NON_INTERACTIVE_KEYBOARD_ALLOWLIST)",
                comp.slug
            );
        }
        for kb in comp.keyboard {
            assert!(
                !kb.key.contains("Arrow keys"),
                "component `{}` uses lowercase `Arrow keys` in KeyboardDoc.key `{}`; use `Arrow Keys`",
                comp.slug,
                kb.key
            );
            let chars: Vec<char> = kb.key.chars().collect();
            for (idx, &ch) in chars.iter().enumerate() {
                if ch == '+' {
                    let prev_ok = idx > 0 && chars[idx - 1] == ' ';
                    let next_ok = idx + 1 < chars.len() && chars[idx + 1] == ' ';
                    assert!(
                        prev_ok && next_ok,
                        "component `{}` has unspaced `+` chord in KeyboardDoc.key `{}`; use spaced ` + ` (e.g. `Shift + Tab`, `Ctrl + V / Cmd + V`)",
                        comp.slug,
                        kb.key
                    );
                }
            }
            for raw_token in kb.key.split(['/', '+']) {
                let token = raw_token.trim();
                let base = token
                    .split_once('(')
                    .map(|(head, _)| head.trim())
                    .unwrap_or(token);
                assert!(
                    !BANNED_KEYBOARD_SHORTHANDS.contains(&token)
                        && !BANNED_KEYBOARD_SHORTHANDS.contains(&base),
                    "component `{}` uses banned shorthand key `{}` in KeyboardDoc.key `{}`",
                    comp.slug,
                    base,
                    kb.key
                );
            }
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
        if in_package
            && trimmed.starts_with("version")
            && let Some((_, val)) = trimmed.split_once('=')
        {
            expected = Some(
                val.split('#')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"')
                    .to_string(),
            );
            break;
        }
    }
    let expected = expected.expect("parent Cargo.toml [package].version");
    assert_eq!(monoxus_site::docs_data::MONOXUS_VERSION, expected);
    assert_eq!(
        monoxus_site::docs_data::MONOXUS_VERSION_TAG,
        format!("v{expected}")
    );
}

fn collect_use_aliases(
    tree: &UseTree,
    unaliased: &mut HashSet<String>,
    aliases: &mut Vec<(String, String)>,
    all_exports: &mut HashSet<String>,
) {
    match tree {
        UseTree::Path(p) => collect_use_aliases(&p.tree, unaliased, aliases, all_exports),
        UseTree::Name(n) => {
            let s = n.ident.to_string();
            unaliased.insert(s.clone());
            all_exports.insert(s);
        }
        UseTree::Rename(r) => {
            let internal = r.ident.to_string();
            let public = r.rename.to_string();
            aliases.push((internal, public.clone()));
            all_exports.insert(public);
        }
        UseTree::Group(g) => {
            for item in &g.items {
                collect_use_aliases(item, unaliased, aliases, all_exports);
            }
        }
        UseTree::Glob(_) => {}
    }
}

fn collect_public_idents_from_dir(dir: &Path, out: &mut HashSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_public_idents_from_dir(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let Ok(src) = fs::read_to_string(&path) else {
                continue;
            };
            let Ok(parsed) = syn::parse_file(&src) else {
                continue;
            };
            for item in parsed.items {
                match item {
                    Item::Struct(s) if matches!(s.vis, syn::Visibility::Public(_)) => {
                        out.insert(s.ident.to_string());
                    }
                    Item::Enum(e) if matches!(e.vis, syn::Visibility::Public(_)) => {
                        out.insert(e.ident.to_string());
                    }
                    Item::Type(t) if matches!(t.vis, syn::Visibility::Public(_)) => {
                        out.insert(t.ident.to_string());
                    }
                    Item::Fn(f) if matches!(f.vis, syn::Visibility::Public(_)) => {
                        out.insert(f.sig.ident.to_string());
                    }
                    Item::Const(c) if matches!(c.vis, syn::Visibility::Public(_)) => {
                        out.insert(c.ident.to_string());
                    }
                    Item::Use(u) if matches!(u.vis, syn::Visibility::Public(_)) => {
                        collect_use_leaf_idents(&u.tree, out);
                    }
                    _ => {}
                }
            }
        }
    }
}

fn find_unqualified_word_matches<'a>(text: &str, targets: &'a HashSet<String>) -> Vec<&'a str> {
    let bytes = text.as_bytes();
    let mut hits = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &text[start..i];
            if let Some(found) = targets.get(word)
            {
                hits.push(found.as_str());
            }
        } else {
            i += 1;
        }
    }
    hits
}

fn collect_markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_markdown_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            out.push(path);
        }
    }
}

#[test]
fn docs_public_namespace_purity_and_types_ref_guards() {
    let root = monoxus_root_dir();
    let namespaces_path = monoxus_src_dir().join("namespaces.rs");
    let src = fs::read_to_string(&namespaces_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", namespaces_path.display()));
    let parsed = syn::parse_file(&src)
        .unwrap_or_else(|e| panic!("failed to parse {}: {e}", namespaces_path.display()));

    let mut unaliased_public_idents: HashSet<String> = HashSet::new();
    let mut root_exports: HashSet<String> = HashSet::new();
    let mut all_aliases: Vec<(String, String)> = Vec::new();
    let mut mod_exports_map: HashMap<String, HashSet<String>> = HashMap::new();

    for item in parsed.items {
        match item {
            Item::Use(u) if matches!(u.vis, syn::Visibility::Public(_)) => {
                collect_use_leaf_idents(&u.tree, &mut root_exports);
            }
            Item::Mod(m) if matches!(m.vis, syn::Visibility::Public(_)) => {
                let mut exports = HashSet::new();
                if let Some((_, items)) = m.content {
                    for inner in items {
                        if let Item::Use(u) = inner
                            && matches!(u.vis, syn::Visibility::Public(_))
                        {
                            collect_use_aliases(
                                &u.tree,
                                &mut unaliased_public_idents,
                                &mut all_aliases,
                                &mut exports,
                            );
                        }
                    }
                }
                mod_exports_map.insert(m.ident.to_string(), exports);
            }
            _ => {}
        }
    }

    let mut foundation_public_idents: HashSet<String> = HashSet::new();
    collect_public_idents_from_dir(
        &root.join("crates/monoxus-dom-foundation/src/foundation"),
        &mut foundation_public_idents,
    );
    collect_public_idents_from_dir(
        &root.join("crates/monoxus-core/src/foundation"),
        &mut foundation_public_idents,
    );
    let ui_sdk_foundation = resolve_ui_sdk_foundation_dir(&root);
    collect_public_idents_from_dir(&ui_sdk_foundation, &mut foundation_public_idents);

    let mut hidden_internal_aliases: HashSet<String> = HashSet::new();
    for (internal, public) in &all_aliases {
        if internal == public
            || internal.ends_with("Props")
            || internal == "Root"
            || unaliased_public_idents.contains(internal)
            || foundation_public_idents.contains(internal)
        {
            continue;
        }
        hidden_internal_aliases.insert(internal.clone());
    }
    for expected_hidden in [
        "AsyncButtonAction",
        "ToastOptions",
        "ToastItem",
        "DialogMode",
    ] {
        assert!(
            hidden_internal_aliases.contains(expected_hidden),
            "expected `{expected_hidden}` to be tracked in hidden_internal_aliases"
        );
    }
    assert_eq!(
        find_unqualified_word_matches("monoxus::dialog::DialogMode", &hidden_internal_aliases),
        vec!["DialogMode"],
        "qualified hidden-alias leaks must be caught"
    );

    let mut legacy_flat_parts: HashSet<String> = HashSet::new();
    for (mod_name, exports) in &mod_exports_map {
        if mod_name != "MonoxusConfig" && mod_name != "Agent" {
            let flat_root = format!("{mod_name}Root");
            if !unaliased_public_idents.contains(&flat_root) && !root_exports.contains(&flat_root) {
                legacy_flat_parts.insert(flat_root);
            }
        }
        for exp in exports {
            if let Some(part) = exp.strip_suffix("Props")
                && !part.is_empty()
                && exports.contains(part)
            {
                let flat = format!("{mod_name}{part}");
                if !unaliased_public_idents.contains(&flat) && !root_exports.contains(&flat) {
                    legacy_flat_parts.insert(flat);
                }
            }
        }
    }
    legacy_flat_parts.insert("AgentProvider".to_string());
    legacy_flat_parts.insert("AgentBoundary".to_string());

    let mut hidden_violations = Vec::new();
    let mut legacy_violations = Vec::new();
    let mut aliased_as_violations = Vec::new();
    let mut anatomy_import_violations = Vec::new();

    for comp in all_component_docs() {
        for hit in find_unqualified_word_matches(comp.description, &hidden_internal_aliases) {
            hidden_violations.push(format!("{}.description: `{hit}`", comp.slug));
        }
        for hit in find_unqualified_word_matches(comp.anatomy, &hidden_internal_aliases) {
            hidden_violations.push(format!("{}.anatomy: `{hit}`", comp.slug));
        }
        for hit in find_unqualified_word_matches(comp.description, &legacy_flat_parts) {
            legacy_violations.push(format!("{}.description: `{hit}`", comp.slug));
        }
        if comp.slug == "checkbox" && comp.description.contains("CheckboxGroup") {
            legacy_violations.push("checkbox.description: `CheckboxGroup`".to_string());
        }

        // Guard 5: zero foundation PlacementSide / Orientation imports in anatomy
        if comp.anatomy.contains("monoxus::foundation::overlay::PlacementSide")
            || comp.anatomy.contains("monoxus::foundation::shared::Orientation")
        {
            anatomy_import_violations.push(comp.slug.to_string());
        }

        for part in comp.parts {
            // Guard 3: zero "also aliased as" in PartDoc.description
            if part.description.contains("also aliased as") {
                aliased_as_violations.push(format!("{}.{}", comp.slug, part.name));
            }
            for hit in find_unqualified_word_matches(part.description, &hidden_internal_aliases) {
                hidden_violations.push(format!("{}.{}.description: `{hit}`", comp.slug, part.name));
            }
            for hit in find_unqualified_word_matches(part.description, &legacy_flat_parts) {
                legacy_violations.push(format!("{}.{}.description: `{hit}`", comp.slug, part.name));
            }
            if comp.slug == "checkbox" && part.description.contains("CheckboxGroup") {
                legacy_violations.push(format!(
                    "checkbox.{}.description: `CheckboxGroup`",
                    part.name
                ));
            }

            for prop in part.props {
                for (field, val) in [
                    ("type_simple", prop.type_simple),
                    ("type_full", prop.type_full),
                    ("description", prop.description),
                ] {
                    for hit in find_unqualified_word_matches(val, &hidden_internal_aliases) {
                        hidden_violations.push(format!(
                            "{}.{}.{}.{field}: `{hit}`",
                            comp.slug, part.name, prop.name
                        ));
                    }
                }
                if let Some(def) = prop.default {
                    for hit in find_unqualified_word_matches(def, &hidden_internal_aliases) {
                        hidden_violations.push(format!(
                            "{}.{}.{}.default: `{hit}`",
                            comp.slug, part.name, prop.name
                        ));
                    }
                }
                for hit in find_unqualified_word_matches(prop.description, &legacy_flat_parts) {
                    legacy_violations.push(format!(
                        "{}.{}.{}.description: `{hit}`",
                        comp.slug, part.name, prop.name
                    ));
                }
                if comp.slug == "checkbox" && prop.description.contains("CheckboxGroup") {
                    legacy_violations.push(format!(
                        "checkbox.{}.{}.description: `CheckboxGroup`",
                        part.name, prop.name
                    ));
                }
            }

            for attr in part.data_attrs {
                for hit in find_unqualified_word_matches(attr.description, &hidden_internal_aliases)
                {
                    hidden_violations.push(format!(
                        "{}.{}.{}.description: `{hit}`",
                        comp.slug, part.name, attr.name
                    ));
                }
                for hit in find_unqualified_word_matches(attr.description, &legacy_flat_parts) {
                    legacy_violations.push(format!(
                        "{}.{}.{}.description: `{hit}`",
                        comp.slug, part.name, attr.name
                    ));
                }
            }
        }

        for kb in comp.keyboard {
            for hit in find_unqualified_word_matches(kb.description, &hidden_internal_aliases) {
                hidden_violations.push(format!(
                    "{}.keyboard[{}]: `{hit}`",
                    comp.slug, kb.key
                ));
            }
            for hit in find_unqualified_word_matches(kb.description, &legacy_flat_parts) {
                legacy_violations.push(format!(
                    "{}.keyboard[{}]: `{hit}`",
                    comp.slug, kb.key
                ));
            }
        }
    }

    // Check types_ref.rs lookup bodies for hidden internal aliases
    let types_ref_keys = [
        "Button::Type",
        "Checkbox::Type",
        "Switch::Type",
        "Toggle::Type",
        "Button::AsyncAction",
        "Accordion::Mode",
        "Dialog::Mode",
        "AlertDialog::Mode",
        "Popover::ModalMode",
        "Popover::ModalProp",
        "ToggleGroup::Mode",
        "ScrollArea::Type",
        "ScrollArea::OverflowEdgeThreshold",
        "Tabs::ActivationMode",
        "Tabs::ActivationDirection",
        "Toast::Position",
        "Toast::Direction",
        "Toast::SwipeDirection",
        "Drawer::Direction",
        "Drawer::SwipeDirection",
        "Separator::Orientation",
        "Field::Orientation",
        "Checkbox::CheckedState",
        "ScrollArea::Orientation",
        "Slider::Orientation",
        "Accordion::Orientation",
        "Carousel::Orientation",
        "Menubar::Orientation",
        "NavigationMenu::Orientation",
        "NavigationMenu::ActivationMode",
        "NavigationMenu::ChangeEventDetails",
        "NavigationMenu::OpenChangeReason",
        "NavigationMenu::LinkSelectEvent",
        "NavigationMenu::OutsideBehavior",
        "RadioGroup::Orientation",
        "Resizable::Orientation",
        "Tabs::Orientation",
        "ToggleGroup::Orientation",
        "Toolbar::Orientation",
        "Accordion::Direction",
        "Resizable::Direction",
        "Tabs::Direction",
        "Toolbar::Direction",
        "Combobox::Mode",
        "Combobox::ScrollAlignment",
        "Combobox::FilterMode",
        "Combobox::AutoHighlight",
        "Combobox::ItemData",
        "Combobox::ItemRenderState",
        "Combobox::HighlightReason",
        "Combobox::HighlightDetails",
        "Combobox::Orientation",
        "Select::Mode",
        "Select::ItemData",
        "Select::Orientation",
        "Tooltip::TrackCursorAxis",
        "Avatar::ImageLoadingStatus",
        "Progress::Status",
        "Slider::ThumbValue",
        "Slider::ThumbAlignment",
        "Slider::ThumbOrderPolicy",
        "Slider::ThumbCollisionBehavior",
        "Slider::LabelPosition",
        "OtpField::ValidationType",
        "OtpField::Pattern",
        "OtpField::TextAlign",
        "OtpField::Mode",
        "OtpField::AutoComplete",
        "OtpField::Snapshot",
        "CloseAutoFocusEvent",
        "Dialog::CloseFocusPolicy",
        "Command::StateSnapshot",
        "Command::FilterCallback",
        "Carousel::Align",
        "Carousel::SlidesPerMove",
        "Carousel::Options",
        "Carousel::Api",
        "Pagination::PageData",
        "Pagination::PageItem",
        "Pagination::PageRange",
        "Pagination::Snapshot",
        "RatingGroup::ItemState",
        "RatingGroup::ItemData",
        "Resizable::Size",
        "Resizable::StorageHandle",
        "Calendar::Mode",
        "Calendar::Snapshot",
        "Calendar::CellSnapshot",
        "RangeCalendar::Snapshot",
        "RangeCalendar::CellSnapshot",
        "CalendarLocale",
        "WeekdayFormat",
        "MonthFormat",
        "YearFormat",
        "SegmentKind",
        "EditableSegmentKind",
        "TimeGranularity",
        "DateField::SegmentItem",
        "DateField::InvalidEvent",
        "TimeField::SegmentItem",
        "TimeField::InvalidEvent",
        "DateRangeField::InputKind",
        "DateRangeField::SegmentItem",
        "DateRangeField::InvalidEvent",
        "TimeRangeField::InputKind",
        "TimeRangeField::SegmentItem",
        "TimeRangeField::InvalidEvent",
        "DatePicker::InvalidEvent",
        "DatePicker::OpenFocusPolicy",
        "DatePicker::CloseFocusPolicy",
        "DatePicker::ScrollLockPolicy",
        "DatePicker::OutsideInteractionPolicy",
        "DateRangePicker::InvalidEvent",
        "DateRangePicker::OpenFocusPolicy",
        "DateRangePicker::CloseFocusPolicy",
        "DateRangePicker::ScrollLockPolicy",
        "DateRangePicker::OutsideInteractionPolicy",
        "FloatingPositionMethod",
        "OpenAutoFocusEvent",
        "EscapeKeyDownEvent",
        "PointerDownOutsideEvent",
        "InteractOutsideEvent",
    ];
    for key in types_ref_keys {
        let def = lookup_type_definition(key, key)
            .unwrap_or_else(|| panic!("expected types_ref definition for `{key}`"));
        for hit in find_unqualified_word_matches(def, &hidden_internal_aliases) {
            hidden_violations.push(format!("types_ref[{key}]: `{hit}`"));
        }
    }

    // Guards 2 & 6: site/content/**/*.md
    let content_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content");
    let mut md_files = Vec::new();
    collect_markdown_files(&content_dir, &mut md_files);
    assert!(!md_files.is_empty(), "expected markdown files in site/content/");

    let forbidden_md_tokens: HashSet<String> = ["AgentHints", "AgentProvider", "AsChildSlot"]
        .into_iter()
        .map(String::from)
        .collect();
    let mut md_forbidden_violations = Vec::new();

    for md_path in md_files {
        let text = fs::read_to_string(&md_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", md_path.display()));
        let rel = md_path
            .strip_prefix(&content_dir)
            .unwrap_or(&md_path)
            .display()
            .to_string();
        for hit in find_unqualified_word_matches(&text, &legacy_flat_parts) {
            legacy_violations.push(format!("content/{rel}: `{hit}`"));
        }
        for hit in find_unqualified_word_matches(&text, &forbidden_md_tokens) {
            md_forbidden_violations.push(format!("content/{rel}: `{hit}`"));
        }
    }

    assert!(
        hidden_violations.is_empty(),
        "Found hidden internal alias leaks:\n{}",
        hidden_violations.join("\n")
    );
    assert!(
        legacy_violations.is_empty(),
        "Found legacy flat part name leaks:\n{}",
        legacy_violations.join("\n")
    );
    assert!(
        aliased_as_violations.is_empty(),
        "Found stale `also aliased as` notes:\n{}",
        aliased_as_violations.join("\n")
    );
    assert!(
        anatomy_import_violations.is_empty(),
        "Found forbidden foundation PlacementSide/Orientation imports in anatomy:\n{}",
        anatomy_import_violations.join("\n")
    );
    assert!(
        md_forbidden_violations.is_empty(),
        "Found forbidden legacy tokens in site/content/**/*.md:\n{}",
        md_forbidden_violations.join("\n")
    );

    // Guard 4: types_ref.rs collision-free & popover-preservation checks
    let button_type = lookup_type_definition("Button::Type", "Button::Type").unwrap();
    let scroll_type = lookup_type_definition("ScrollArea::Type", "ScrollArea::Type").unwrap();
    assert_ne!(button_type, scroll_type);

    let acc_mode = lookup_type_definition("Accordion::Mode", "Accordion::Mode").unwrap();
    let dlg_mode = lookup_type_definition("Dialog::Mode", "Dialog::Mode").unwrap();
    let tg_mode = lookup_type_definition("ToggleGroup::Mode", "ToggleGroup::Mode").unwrap();
    assert_ne!(acc_mode, dlg_mode);
    assert_ne!(acc_mode, tg_mode);
    assert_ne!(dlg_mode, tg_mode);

    let sep_orient =
        lookup_type_definition("Separator::Orientation", "Separator::Orientation").unwrap();
    assert!(
        !sep_orient.contains("Both"),
        "Separator::Orientation must not contain Both: {sep_orient}"
    );

    let acc_orient =
        lookup_type_definition("Accordion::Orientation", "Accordion::Orientation").unwrap();
    assert!(
        acc_orient.contains("Vertical, // default"),
        "Accordion::Orientation must default to Vertical: {acc_orient}"
    );

    let drawer_dir = lookup_type_definition("Drawer::Direction", "Drawer::Direction").unwrap();
    for v in ["Bottom", "Top", "Left", "Right"] {
        assert!(drawer_dir.contains(v), "Drawer::Direction missing {v}");
    }
    assert!(!drawer_dir.contains("Ltr") && !drawer_dir.contains("Rtl"));

    let drawer_swipe =
        lookup_type_definition("Drawer::SwipeDirection", "Drawer::SwipeDirection").unwrap();
    assert!(drawer_swipe.contains("Down") && drawer_swipe.contains("Up"));
    assert!(!drawer_swipe.contains("Top") && !drawer_swipe.contains("Bottom"));

    let field_orient = lookup_type_definition("Field::Orientation", "Field::Orientation").unwrap();
    assert!(field_orient.contains("Responsive"));

    let toast_dir = lookup_type_definition("Toast::Direction", "Toast::Direction").unwrap();
    assert!(toast_dir.contains("Auto"));

    for comp in [
        "Combobox",
        "DatePicker",
        "DateRangePicker",
        "PreviewCard",
        "NavigationMenu",
        "Popover",
        "Select",
        "Toast",
        "Tooltip",
    ] {
        let side_key = format!("{comp}::Side");
        let align_key = format!("{comp}::Align");
        assert!(
            lookup_type_definition(&side_key, &side_key).is_some(),
            "missing types_ref entry for {side_key}"
        );
        assert!(
            lookup_type_definition(&align_key, &align_key).is_some(),
            "missing types_ref entry for {align_key}"
        );
    }

    for extra_key in [
        "Checkbox::CheckedState",
        "ScrollArea::Orientation",
        "ScrollArea::OverflowEdgeThreshold",
        "Slider::Orientation",
        "Resizable::Direction",
    ] {
        assert!(
            lookup_type_definition(extra_key, extra_key).is_some(),
            "missing types_ref entry for {extra_key}"
        );
    }

    assert_eq!(
        lookup_type_definition("UnknownComp::Direction", "Option<UnknownComp::Direction>"),
        None,
        "unknown component-qualified path must not fall back to foundation Direction"
    );
}

#[test]
fn anatomy_is_strictly_structural_only() {
    let (atomic_exports, namespace_parts) = parse_monoxus_namespaces();
    let mut violations = Vec::new();

    for comp in all_component_docs() {
        let slug = comp.slug;
        let anatomy = comp.anatomy.trim();

        // Rule 1: Starts with `use monoxus::` and contains `rsx! {`
        if !anatomy.starts_with("use monoxus::") {
            violations.push(format!("{slug}: anatomy must start with `use monoxus::`"));
        }
        let Some(rsx_pos) = anatomy.find("rsx! {") else {
            violations.push(format!("{slug}: anatomy must contain `rsx! {{`"));
            continue;
        };

        // Rule 2: Zero `monoxus::foundation::` imports
        if anatomy.contains("monoxus::foundation::") {
            violations.push(format!(
                "{slug}: anatomy must not import `monoxus::foundation::*`"
            ));
        }

        let rsx_body = &anatomy[rsx_pos + "rsx! {".len()..];
        let mut prev_leaf: Option<String> = None;

        for (line_idx, raw_line) in rsx_body.lines().enumerate() {
            let line_no = line_idx + 1;
            let code_part = raw_line.split("//").next().unwrap_or("").trim();
            if code_part.is_empty() {
                continue;
            }

            // Rule 3: Zero quoted string literals outside `//` comments
            if code_part.contains('"') {
                violations.push(format!(
                    "{slug} (rsx L{line_no}): quoted string literal forbidden in anatomy: `{code_part}`"
                ));
            }

            // Rule 4: Zero prop assignments (`<lowercase_ident>:` single colon, not `::`)
            let bytes = code_part.as_bytes();
            for i in 0..bytes.len() {
                if bytes[i] == b':' {
                    let prev_colon = i > 0 && bytes[i - 1] == b':';
                    let next_colon = i + 1 < bytes.len() && bytes[i + 1] == b':';
                    if !prev_colon && !next_colon {
                        // Walk backwards to inspect identifier before `:`
                        let mut start = i;
                        while start > 0
                            && (bytes[start - 1].is_ascii_alphanumeric()
                                || bytes[start - 1] == b'_'
                                || bytes[start - 1] == b'#')
                        {
                            start -= 1;
                        }
                        let ident = &code_part[start..i];
                        if ident
                            .chars()
                            .next()
                            .is_some_and(|c| c.is_ascii_lowercase())
                        {
                            violations.push(format!(
                                "{slug} (rsx L{line_no}): prop assignment `{ident}:` forbidden in anatomy: `{code_part}`"
                            ));
                        }
                    }
                }
            }

            // Rule 5: Zero control flow / closures (`for `, `match `, `move |`)
            for kw in ["for ", "match ", "move |"] {
                if code_part.contains(kw) {
                    violations.push(format!(
                        "{slug} (rsx L{line_no}): control flow `{kw}` forbidden in anatomy: `{code_part}`"
                    ));
                }
            }

            // Rules 5b & 6: Every `<Ident>` or `<Ns>::<Part>` opening `{` must be a valid public PascalCase export
            if let Some(before_brace) = code_part.split('{').next() {
                let token = before_brace.trim();
                if !token.is_empty() && token != "}" {
                    if token
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_lowercase())
                    {
                        violations.push(format!(
                            "{slug} (rsx L{line_no}): raw HTML element `{token}` forbidden in anatomy"
                        ));
                    } else if let Some((ns, part)) = token.split_once("::") {
                        let valid = namespace_parts
                            .get(ns)
                            .is_some_and(|parts| parts.contains(part));
                        if !valid {
                            violations.push(format!(
                                "{slug} (rsx L{line_no}): `{token}` is not a valid public part in `namespaces.rs`"
                            ));
                        }
                    } else if !atomic_exports.contains(token) && !namespace_parts.contains_key(token)
                    {
                        violations.push(format!(
                            "{slug} (rsx L{line_no}): `{token}` is not a valid public root export in `namespaces.rs`"
                        ));
                    }
                }
            }

            // Rule 7: Zero duplicate consecutive sibling leaf lines (`Part {}`)
            if code_part.ends_with("{}") {
                if prev_leaf.as_deref() == Some(code_part) {
                    violations.push(format!(
                        "{slug} (rsx L{line_no}): duplicate consecutive sibling leaf `{code_part}`"
                    ));
                }
                prev_leaf = Some(code_part.to_string());
            } else {
                prev_leaf = None;
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Found {} structural-only anatomy violations:\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn no_external_brand_prose_in_api_schema_and_tokens() {
    const FORBIDDEN: &[&str] = &["base ui", "base-ui", "bits ui", "bits-ui", "radix"];
    let mut violations = Vec::new();

    let check_prose = |where_: &str, text: &str, out: &mut Vec<String>| {
        // Strip legitimate literal `--radix-*` and `data-radix-*` runtime identifiers before checking `radix`.
        let sanitized = text
            .to_ascii_lowercase()
            .replace("--radix-", "")
            .replace("data-radix-", "");
        for needle in FORBIDDEN {
            if sanitized.contains(needle) {
                out.push(format!(
                    "{where_}: forbidden external brand token `{needle}` in `{text}`"
                ));
            }
        }
    };

    for comp in all_component_docs() {
        let slug = comp.slug;
        check_prose(
            &format!("{slug}.description"),
            comp.description,
            &mut violations,
        );
        check_prose(&format!("{slug}.anatomy"), comp.anatomy, &mut violations);
        check_prose(&format!("{slug}.keywords"), comp.keywords, &mut violations);
        for part in comp.parts {
            check_prose(
                &format!("{slug}.{}.description", part.name),
                part.description,
                &mut violations,
            );
            for prop in part.props {
                check_prose(
                    &format!("{slug}.{}.{}.description", part.name, prop.name),
                    prop.description,
                    &mut violations,
                );
            }
            for attr in part.data_attrs {
                check_prose(
                    &format!("{slug}.{}.{}.description", part.name, attr.name),
                    attr.description,
                    &mut violations,
                );
            }
            for var in part.css_vars {
                check_prose(
                    &format!("{slug}.{}.{}.description", part.name, var.name),
                    var.description,
                    &mut violations,
                );
            }
        }
        for kb in comp.keyboard {
            check_prose(
                &format!("{slug}.keyboard.{}.description", kb.key),
                kb.description,
                &mut violations,
            );
        }
    }

    // Also scan CSS_TOKENS_SNIPPET in site/build.rs
    let build_rs_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("build.rs");
    let build_rs = fs::read_to_string(&build_rs_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", build_rs_path.display()));
    if let Some(start) = build_rs.find("const CSS_TOKENS_SNIPPET")
        && let Some(end_rel) = build_rs[start..].find("\"#;")
    {
        let snippet = &build_rs[start..start + end_rel];
        check_prose("build.rs::CSS_TOKENS_SNIPPET", snippet, &mut violations);
    }

    assert!(
        violations.is_empty(),
        "Found {} external brand prose violations:\n{}",
        violations.len(),
        violations.join("\n")
    );
}

fn has_balanced_delimiters(ty: &str) -> bool {
    let bytes = ty.as_bytes();
    let mut angle = 0isize;
    let mut paren = 0isize;
    for (idx, ch) in ty.char_indices() {
        match ch {
            '<' => angle += 1,
            '>' => {
                if idx > 0 && bytes[idx - 1] == b'-' {
                    continue;
                }
                angle -= 1;
                if angle < 0 {
                    return false;
                }
            }
            '(' => paren += 1,
            ')' => {
                paren -= 1;
                if paren < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    angle == 0 && paren == 0
}

#[test]
fn formatted_prop_types_use_uniform_fnmut_and_balanced_delimiters() {
    const FORBIDDEN_TOKENS: &[&str] = &[
        "Callback<",
        "EventHandler<",
        "Button::AsyncAction",
        "Option<FnMut",
    ];

    let mut violations = Vec::new();
    for comp in all_component_docs() {
        for part in comp.parts {
            for prop in part.props {
                let collapsed = format_collapsed_type(prop.type_simple);
                let expanded = format_expanded_type(prop.type_full);
                for (kind, rendered) in [("collapsed", &collapsed), ("expanded", &expanded)] {
                    for forbidden in FORBIDDEN_TOKENS {
                        if rendered.contains(forbidden) {
                            violations.push(format!(
                                "{}.{}.{} ({kind}): forbidden raw closure token `{forbidden}` in `{rendered}`",
                                comp.slug, part.name, prop.name
                            ));
                        }
                    }
                    if !has_balanced_delimiters(rendered) {
                        violations.push(format!(
                            "{}.{}.{} ({kind}): unbalanced `<>` or `()` in `{rendered}`",
                            comp.slug, part.name, prop.name
                        ));
                    }
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Found {} formatted prop type violations:\n{}",
        violations.len(),
        violations.join("\n")
    );
}

struct JsonCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonCursor<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn consume(&mut self, expected: u8) -> bool {
        self.skip_ws();
        if self.peek() == Some(expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        if self.pos + 4 > self.bytes.len() {
            return None;
        }
        let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4]).ok()?;
        let value = u16::from_str_radix(hex, 16).ok()?;
        self.pos += 4;
        Some(value)
    }

    fn parse_string(&mut self) -> Option<String> {
        self.skip_ws();
        if self.peek() != Some(b'"') {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Some(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self.bytes.get(self.pos)?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code)
                            && self.pos + 2 <= self.bytes.len()
                            && self.bytes[self.pos] == b'\\'
                            && self.bytes[self.pos + 1] == b'u'
                        {
                            self.pos += 2;
                            let low = self.parse_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return None;
                            }
                            let combined = 0x10000
                                + (((u32::from(code) - 0xD800) << 10) | (u32::from(low) - 0xDC00));
                            out.push(char::from_u32(combined)?);
                        } else {
                            out.push(char::from_u32(u32::from(code))?);
                        }
                    }
                    _ => return None,
                }
            } else {
                let rest = std::str::from_utf8(&self.bytes[self.pos..]).ok()?;
                let ch = rest.chars().next()?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        None
    }

    fn skip_string(&mut self) -> bool {
        self.skip_ws();
        if self.peek() != Some(b'"') {
            return false;
        }
        self.pos += 1;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b'"' => {
                    self.pos += 1;
                    return true;
                }
                b'\\' => {
                    self.pos += 2;
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        false
    }

    fn skip_value(&mut self) -> bool {
        self.skip_ws();
        match self.peek() {
            Some(b'"') => self.skip_string(),
            Some(b'{') => {
                self.pos += 1;
                if self.consume(b'}') {
                    return true;
                }
                loop {
                    if !self.skip_string() || !self.consume(b':') || !self.skip_value() {
                        return false;
                    }
                    if self.consume(b',') {
                        continue;
                    }
                    return self.consume(b'}');
                }
            }
            Some(b'[') => {
                self.pos += 1;
                if self.consume(b']') {
                    return true;
                }
                loop {
                    if !self.skip_value() {
                        return false;
                    }
                    if self.consume(b',') {
                        continue;
                    }
                    return self.consume(b']');
                }
            }
            Some(_) => {
                let start = self.pos;
                while self.pos < self.bytes.len() {
                    let b = self.bytes[self.pos];
                    if b.is_ascii_whitespace() || matches!(b, b',' | b'}' | b']') {
                        break;
                    }
                    self.pos += 1;
                }
                self.pos > start
            }
            None => false,
        }
    }
}

fn parse_cargo_metadata_package_manifest(
    metadata_json: &str,
    package_name: &str,
) -> Option<PathBuf> {
    let mut cursor = JsonCursor::new(metadata_json);
    if !cursor.consume(b'{') || cursor.consume(b'}') {
        return None;
    }
    loop {
        let key = cursor.parse_string()?;
        if !cursor.consume(b':') {
            return None;
        }
        if key == "packages" {
            if !cursor.consume(b'[') || cursor.consume(b']') {
                return None;
            }
            loop {
                if !cursor.consume(b'{') {
                    return None;
                }
                let mut name: Option<String> = None;
                let mut manifest_path: Option<String> = None;
                if !cursor.consume(b'}') {
                    loop {
                        let field = cursor.parse_string()?;
                        if !cursor.consume(b':') {
                            return None;
                        }
                        if field == "name" {
                            name = Some(cursor.parse_string()?);
                        } else if field == "manifest_path" {
                            manifest_path = Some(cursor.parse_string()?);
                        } else if !cursor.skip_value() {
                            return None;
                        }
                        if cursor.consume(b',') {
                            continue;
                        }
                        if !cursor.consume(b'}') {
                            return None;
                        }
                        break;
                    }
                }
                if name.as_deref() == Some(package_name) {
                    return manifest_path.map(PathBuf::from);
                }
                if cursor.consume(b',') {
                    continue;
                }
                if !cursor.consume(b']') {
                    return None;
                }
                return None;
            }
        } else if !cursor.skip_value() {
            return None;
        }
        if cursor.consume(b',') {
            continue;
        }
        return None;
    }
}

fn resolve_ui_sdk_foundation_via_metadata() -> PathBuf {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let output = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--manifest-path"])
        .arg(&manifest_path)
        .output()
        .expect("run `cargo metadata --format-version 1` to locate ui-sdk");
    assert!(
        output.status.success(),
        "`cargo metadata` failed with status {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout =
        String::from_utf8(output.stdout).expect("`cargo metadata` stdout must be valid UTF-8");
    let ui_sdk_manifest = parse_cargo_metadata_package_manifest(&stdout, "ui-sdk")
        .expect("locate `ui-sdk` package in `cargo metadata` output");
    let foundation_dir = ui_sdk_manifest
        .parent()
        .expect("`ui-sdk` manifest_path must have a parent directory")
        .join("src/foundation");
    assert!(
        foundation_dir.is_dir(),
        "resolved ui-sdk foundation directory does not exist: {}",
        foundation_dir.display()
    );
    foundation_dir
}

fn resolve_ui_sdk_foundation_dir(monoxus_root: &Path) -> PathBuf {
    let sibling = monoxus_root.join("../ui-sdk/src/foundation");
    if sibling.is_dir() {
        sibling
    } else {
        resolve_ui_sdk_foundation_via_metadata()
    }
}

#[test]
fn ui_sdk_foundation_metadata_fallback_resolves_package_manifest() {
    let sample = r#"{
        "version": 1,
        "packages": [
            {
                "name": "monoxus-core",
                "dependencies": [{"name": "ui-sdk", "req": "^0.5.0"}],
                "manifest_path": "/wrong/monoxus-core/Cargo.toml"
            },
            {
                "manifest_path": "C:\\Users\\ci\\.cargo\\registry\\src\\ui-sdk-0.5.0\\Cargo.toml",
                "name": "ui-sdk"
            }
        ]
    }"#;
    assert_eq!(
        parse_cargo_metadata_package_manifest(sample, "ui-sdk"),
        Some(PathBuf::from(
            r"C:\Users\ci\.cargo\registry\src\ui-sdk-0.5.0\Cargo.toml"
        ))
    );
    let resolved = resolve_ui_sdk_foundation_via_metadata();
    assert!(
        resolved.is_dir(),
        "cargo metadata fallback must resolve an existing ui-sdk/src/foundation dir: {}",
        resolved.display()
    );
}
