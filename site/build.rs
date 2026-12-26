use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pulldown_cmark::{CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use syntax_highlight::{
    BuiltinHighlighter, CodeHighlighter, Language, html_escape, render_html_spans,
};

#[allow(dead_code)]
#[path = "src/api_schema/mod.rs"]
mod api_schema;

struct TocEntry {
    id: String,
    title: String,
    level: u8,
}

struct CompiledDoc {
    section: String,
    slug: String,
    title: String,
    description: String,
    html: String,
    raw_md: String,
    toc: Vec<TocEntry>,
    keywords: String,
}

const CSS_TOKENS_SNIPPET: &str = r#"/* Monoxus primitives expose semantic state via data-* attributes */
[data-state="open"]   { /* open / active / expanded styling */ }
[data-state="closed"] { /* closed / collapsed styling */ }
[data-disabled]       { opacity: 0.5; pointer-events: none; }

/* Tailwind v4 theme variables used in demos */
@theme inline {
  --color-background: var(--background);
  --color-foreground: var(--foreground);
  --color-muted: var(--muted);
  --color-dark: var(--dark);
  --color-border-card: var(--border-card);
}

/* 2-rAF height transitions for Accordion & Collapsible panels */
/* Apply directly via Tailwind utilities:
   overflow-hidden h-(--monoxus-accordion-content-height) transition-[height] duration-200 ease-out data-[starting-style]:h-0 data-[ending-style]:h-0
   overflow-hidden h-(--monoxus-collapsible-content-height) transition-[height] duration-200 ease-out data-[starting-style]:h-0 data-[ending-style]:h-0
*/

/* Stacked toast viewport physics */
.monoxus-toast-viewport {
  position: fixed;
  width: var(--width, 356px);
  z-index: 60;
  pointer-events: none;
}
.monoxus-toast-viewport[data-x-position="right"] { right: var(--offset-right, 24px); }
.monoxus-toast-viewport[data-y-position="bottom"] { bottom: var(--offset-bottom, 24px); --lift: -1; }
.monoxus-toast-viewport > [role="dialog"],
.monoxus-toast-viewport > [role="alertdialog"] {
  --gap: 12px;
  --peek: 12px;
  --scale: calc(max(0, 1 - (var(--toast-index, 0) * 0.08)));
  --shrink: calc(1 - var(--scale));
  --height: var(--toast-frontmost-height, var(--toast-height, auto));
  --offset-y: calc(var(--lift, -1) * (var(--toast-offset-y, 0px) + var(--toast-index, 0) * var(--gap)) + var(--toast-swipe-movement-y, 0px));
  position: absolute;
  bottom: 0;
  width: 100%;
  height: var(--height);
  pointer-events: auto;
  transform: translateX(var(--toast-swipe-movement-x, 0px))
    translateY(calc(var(--toast-swipe-movement-y, 0px) + var(--lift, -1) * (var(--toast-index, 0) * var(--peek) + var(--shrink) * var(--toast-frontmost-height, 0px))))
    scale(var(--scale));
  transition: transform 350ms cubic-bezier(0.22, 1, 0.36, 1), opacity 300ms ease, height 200ms ease;
}
.monoxus-toast-viewport > [role="dialog"][data-expanded],
.monoxus-toast-viewport > [role="alertdialog"][data-expanded] {
  transform: translateX(var(--toast-swipe-movement-x, 0px)) translateY(var(--offset-y));
  height: var(--toast-height, auto);
}"#;

fn main() {
    println!("cargo:rerun-if-changed=content");
    println!("cargo:rerun-if-changed=src/api_schema");
    println!("cargo:rerun-if-changed=src/stories/snippets");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../Cargo.toml");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let content_dir = manifest_dir.join("content");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let public_dir = manifest_dir.join("public");
    let tailwind_css = manifest_dir.join("assets").join("tailwind.css");

    if !tailwind_css.exists() {
        if let Some(parent) = tailwind_css.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(&tailwind_css, "/* placeholder until dx builds tailwind */\n")
            .expect("write placeholder assets/tailwind.css");
    }

    let mut md_files = Vec::new();
    collect_markdown_files(&content_dir, &mut md_files);
    md_files.sort();

    let mut docs = Vec::new();
    for path in md_files {
        let rel = path
            .strip_prefix(&content_dir)
            .expect("content file under content/");
        let mut components = rel.components();
        let section = components
            .next()
            .and_then(|c| c.as_os_str().to_str())
            .unwrap_or("overview")
            .to_string();
        let slug = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("index")
            .to_string();

        let raw_file = fs::read_to_string(&path).expect("read markdown file");
        let (title, description, body) = parse_frontmatter(&raw_file);
        let (html, toc, keywords) = compile_markdown(body, &title, &description);

        let clean_md = format!("# {title}\n\n> {description}\n\n{}", body.trim());
        docs.push(CompiledDoc {
            section,
            slug,
            title,
            description,
            html,
            raw_md: clean_md,
            toc,
            keywords,
        });
    }

    docs.sort_by(|a, b| doc_sort_key(a).cmp(&doc_sort_key(b)));

    write_docs_gen(&out_dir.join("docs_gen.rs"), &manifest_dir, &docs);
    write_public_outputs(&manifest_dir, &public_dir, &docs);
}

fn doc_sort_key(doc: &CompiledDoc) -> (u8, &str, usize, &str) {
    let section_rank = match doc.section.as_str() {
        "overview" => 0,
        "guides" => 1,
        _ => 2,
    };
    let slug_rank = match (doc.section.as_str(), doc.slug.as_str()) {
        ("overview", "introduction") => 0,
        ("overview", "getting-started") => 1,
        ("overview", "accessibility") => 2,
        ("guides", "styling") => 0,
        ("guides", "composition") => 1,
        _ => usize::MAX,
    };
    (section_rank, doc.section.as_str(), slug_rank, doc.slug.as_str())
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

fn parse_frontmatter(input: &str) -> (String, String, &str) {
    let trimmed = input.trim_start_matches('\u{feff}');
    if let Some(rest) = trimmed.strip_prefix("---\n")
        && let Some(end_idx) = rest.find("\n---\n")
    {
        let fm = &rest[..end_idx];
        let body = &rest[end_idx + 5..];
        let mut title = String::new();
        let mut description = String::new();
        for line in fm.lines() {
            if let Some(val) = line.strip_prefix("title:") {
                title = val.trim().trim_matches('"').to_string();
            } else if let Some(val) = line.strip_prefix("description:") {
                description = val.trim().trim_matches('"').to_string();
            }
        }
        return (title, description, body);
    }
    (String::new(), String::new(), input)
}

fn slugify(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "section".to_string()
    } else {
        out
    }
}

type HeadingAttr<'a> = (CowStr<'a>, Option<CowStr<'a>>);
type OpenHeading<'a> = (
    HeadingLevel,
    Option<CowStr<'a>>,
    Vec<CowStr<'a>>,
    Vec<HeadingAttr<'a>>,
);

fn compile_markdown(body: &str, title: &str, description: &str) -> (String, Vec<TocEntry>, String) {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_HEADING_ATTRIBUTES;
    let parser = Parser::new_ext(body, options);

    let mut events_out: Vec<Event<'_>> = Vec::new();
    let mut toc: Vec<TocEntry> = Vec::new();
    let mut slug_counts: HashMap<String, usize> = HashMap::new();
    let mut heading_keywords: Vec<String> = Vec::new();

    let mut in_heading: Option<OpenHeading<'_>> = None;
    let mut heading_events: Vec<Event<'_>> = Vec::new();
    let mut heading_text = String::new();

    let mut in_code_block: Option<String> = None;
    let mut code_buffer = String::new();

    for event in parser {
        if let Some(ref lang) = in_code_block {
            match event {
                Event::Text(t) => code_buffer.push_str(&t),
                Event::End(TagEnd::CodeBlock) => {
                    let highlighted = highlight_code(lang, &code_buffer);
                    let lang_attr = html_escape(lang);
                    let html = format!(
                        r#"<pre class="code-block" data-lang="{lang_attr}"><code>{highlighted}</code></pre>"#
                    );
                    events_out.push(Event::Html(html.into()));
                    in_code_block = None;
                    code_buffer.clear();
                }
                _ => {}
            }
            continue;
        }

        if let Some((level, orig_id, classes, attrs)) = in_heading.take() {
            match event {
                Event::End(TagEnd::Heading(_)) => {
                    let level_num = match level {
                        HeadingLevel::H1 => 1,
                        HeadingLevel::H2 => 2,
                        HeadingLevel::H3 => 3,
                        HeadingLevel::H4 => 4,
                        HeadingLevel::H5 => 5,
                        HeadingLevel::H6 => 6,
                    };
                    let mut final_id = orig_id.map(|s| s.into_string());
                    if matches!(level, HeadingLevel::H2 | HeadingLevel::H3) {
                        let base_slug = final_id.take().unwrap_or_else(|| slugify(&heading_text));
                        let count = slug_counts.entry(base_slug.clone()).or_insert(0);
                        *count += 1;
                        let unique_slug = if *count == 1 {
                            base_slug
                        } else {
                            format!("{base_slug}-{count}")
                        };
                        heading_keywords.push(heading_text.trim().to_string());
                        toc.push(TocEntry {
                            id: unique_slug.clone(),
                            title: heading_text.trim().to_string(),
                            level: level_num,
                        });
                        final_id = Some(unique_slug);
                    }
                    events_out.push(Event::Start(Tag::Heading {
                        level,
                        id: final_id.map(CowStr::from),
                        classes,
                        attrs,
                    }));
                    events_out.append(&mut heading_events);
                    events_out.push(Event::End(TagEnd::Heading(level)));
                    heading_text.clear();
                }
                other => {
                    match &other {
                        Event::Text(t) | Event::Code(t) => heading_text.push_str(t),
                        Event::SoftBreak | Event::HardBreak => heading_text.push(' '),
                        _ => {}
                    }
                    heading_events.push(other);
                    in_heading = Some((level, orig_id, classes, attrs));
                }
            }
            continue;
        }

        match event {
            Event::Start(Tag::Heading {
                level,
                id,
                classes,
                attrs,
            }) => {
                in_heading = Some((level, id, classes, attrs));
                heading_events.clear();
                heading_text.clear();
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) => {
                in_code_block = Some(lang.trim().to_string());
                code_buffer.clear();
            }
            other => events_out.push(other),
        }
    }

    let mut html_out = String::new();
    pulldown_cmark::html::push_html(&mut html_out, events_out.into_iter());

    let mut keywords = format!("{title} {description}");
    if !heading_keywords.is_empty() {
        keywords.push(' ');
        keywords.push_str(&heading_keywords.join(" "));
    }

    (html_out, toc, keywords)
}

fn read_component_demo_source(manifest_dir: &Path, slug: &str) -> String {
    let snippet_path = manifest_dir
        .join("src")
        .join("stories")
        .join("snippets")
        .join(format!("{slug}.rs"));
    fs::read_to_string(&snippet_path).unwrap_or_default()
}

fn write_docs_gen(out_path: &Path, manifest_dir: &Path, docs: &[CompiledDoc]) {
    let component_docs = api_schema::all_component_docs();

    let mut out = String::new();
    out.push_str("pub static ALL_MARKDOWN_DOCS: &[MarkdownDoc] = &[\n");
    for doc in docs {
        out.push_str("    MarkdownDoc {\n");
        out.push_str(&format!("        section: {:?},\n", doc.section));
        out.push_str(&format!("        slug: {:?},\n", doc.slug));
        out.push_str(&format!("        title: {:?},\n", doc.title));
        out.push_str(&format!("        description: {:?},\n", doc.description));
        out.push_str(&format!("        html: {:?},\n", doc.html));
        out.push_str(&format!("        raw_md: {:?},\n", doc.raw_md));
        out.push_str("        toc: &[\n");
        for item in &doc.toc {
            out.push_str(&format!(
                "            TocItem {{ id: {:?}, title: std::borrow::Cow::Borrowed({:?}), level: {} }},\n",
                item.id, item.title, item.level
            ));
        }
        out.push_str("        ],\n");
        out.push_str("    },\n");
    }
    out.push_str("];\n\n");

    out.push_str("pub static ALL_SEARCH_ENTRIES: &[SearchEntry] = &[\n");
    for doc in docs {
        let path = format!("/docs/{}/{}", doc.section, doc.slug);
        let section_label = match doc.section.as_str() {
            "overview" => "Overview",
            "guides" => "Guides",
            other => other,
        };
        out.push_str("    SearchEntry {\n");
        out.push_str(&format!("        title: {:?},\n", doc.title));
        out.push_str(&format!("        description: {:?},\n", doc.description));
        out.push_str(&format!("        section: {:?},\n", section_label));
        out.push_str(&format!("        path: {:?},\n", path));
        out.push_str(&format!("        keywords: {:?},\n", doc.keywords));
        out.push_str("    },\n");
    }
    for comp in component_docs {
        let path = format!("/docs/components/{}", comp.slug);
        out.push_str("    SearchEntry {\n");
        out.push_str(&format!("        title: {:?},\n", comp.title));
        out.push_str(&format!("        description: {:?},\n", comp.description));
        out.push_str("        section: \"Components\",\n");
        out.push_str(&format!("        path: {:?},\n", path));
        out.push_str(&format!("        keywords: {:?},\n", comp.keywords));
        out.push_str("    },\n");
    }
    out.push_str("];\n\n");

    out.push_str("pub static SIDEBAR_COMPONENT_ITEMS: &[NavItem] = &[\n");
    for comp in component_docs {
        let path = format!("/docs/components/{}", comp.slug);
        out.push_str("    NavItem {\n");
        out.push_str(&format!("        title: {:?},\n", comp.title));
        out.push_str(&format!("        path: {:?},\n", path));
        out.push_str("        badge: None,\n");
        out.push_str("    },\n");
    }
    out.push_str("];\n\n");

    let monoxus_version = read_parent_crate_version(manifest_dir);
    let monoxus_version_tag = format!("v{monoxus_version}");
    out.push_str(&format!(
        "pub const MONOXUS_VERSION: &str = {:?};\n",
        monoxus_version
    ));
    out.push_str(&format!(
        "pub const MONOXUS_VERSION_TAG: &str = {:?};\n\n",
        monoxus_version_tag
    ));

    out.push_str(&format!(
        "pub const CSS_TOKENS_SNIPPET: &str = {:?};\n",
        CSS_TOKENS_SNIPPET
    ));
    out.push_str(&format!(
        "pub const HIGHLIGHTED_CSS_TOKENS: &str = {:?};\n\n",
        highlight_language(Language::Css, CSS_TOKENS_SNIPPET)
    ));

    out.push_str("pub fn highlighted_anatomy(slug: &str) -> &'static str {\n");
    out.push_str("    match slug {\n");
    for comp in component_docs {
        let highlighted = highlight_language(Language::Rust, comp.anatomy);
        out.push_str(&format!("        {:?} => {:?},\n", comp.slug, highlighted));
    }
    out.push_str("        _ => \"\",\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("pub fn highlighted_demo(slug: &str) -> &'static str {\n");
    out.push_str("    match slug {\n");
    for comp in component_docs {
        let demo_src = read_component_demo_source(manifest_dir, comp.slug);
        let highlighted = highlight_language(Language::Rust, &demo_src);
        out.push_str(&format!("        {:?} => {:?},\n", comp.slug, highlighted));
    }
    out.push_str("        _ => \"\",\n");
    out.push_str("    }\n");
    out.push_str("}\n");

    fs::write(out_path, out).expect("write docs_gen.rs");
}

fn read_parent_crate_version(manifest_dir: &Path) -> String {
    let parent_manifest = manifest_dir.join("../Cargo.toml");
    let raw = fs::read_to_string(&parent_manifest)
        .unwrap_or_else(|e| panic!("read {}: {e}", parent_manifest.display()));
    let mut in_package = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_package = trimmed == "[package]";
            continue;
        }
        if in_package
            && let Some(rest) = trimmed.strip_prefix("version")
        {
            let rest = rest.trim_start();
            if let Some(val) = rest.strip_prefix('=') {
                let version = val
                    .split('#')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"')
                    .to_string();
                if !version.is_empty() {
                    return version;
                }
            }
        }
    }
    panic!(
        "missing [package].version in {}",
        parent_manifest.display()
    );
}

fn write_if_changed(path: &Path, content: &str) {
    if fs::read_to_string(path).ok().as_deref() == Some(content) {
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp_name = format!(
        ".{}.tmp-{}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("out"),
        std::process::id()
    );
    let tmp_path = path.with_file_name(tmp_name);
    fs::write(&tmp_path, content)
        .unwrap_or_else(|e| panic!("write temp {}: {e}", tmp_path.display()));
    fs::rename(&tmp_path, path)
        .unwrap_or_else(|e| panic!("rename {} -> {}: {e}", tmp_path.display(), path.display()));
}

fn prune_unexpected_markdown_files(dir: &Path, expected: &HashSet<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_dotfile = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with('.'));
        if is_dotfile || path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        if !expected.contains(&path)
            && let Err(err) = fs::remove_file(&path)
            && err.kind() != ErrorKind::NotFound
        {
            panic!("prune stale markdown {}: {err}", path.display());
        }
    }
}

fn write_public_outputs(manifest_dir: &Path, public_dir: &Path, docs: &[CompiledDoc]) {
    let _ = fs::create_dir_all(public_dir);

    let mut expected_md_files: HashSet<PathBuf> = HashSet::new();
    let mut managed_dirs: HashSet<PathBuf> = HashSet::from([
        public_dir.join("docs").join("overview"),
        public_dir.join("docs").join("guides"),
        public_dir.join("docs").join("components"),
    ]);

    for doc in docs {
        let target_dir = public_dir.join("docs").join(&doc.section);
        let _ = fs::create_dir_all(&target_dir);
        let target_file = target_dir.join(format!("{}.md", doc.slug));
        write_if_changed(&target_file, &doc.raw_md);
        expected_md_files.insert(target_file);
        managed_dirs.insert(target_dir);
    }

    let components_dir = public_dir.join("docs").join("components");
    let _ = fs::create_dir_all(&components_dir);
    for comp in api_schema::all_component_docs() {
        let demo_src = read_component_demo_source(manifest_dir, comp.slug);
        let comp_md = api_schema::component_to_markdown(comp, &demo_src);
        let target_file = components_dir.join(format!("{}.md", comp.slug));
        write_if_changed(&target_file, &comp_md);
        expected_md_files.insert(target_file);
    }

    for dir in &managed_dirs {
        prune_unexpected_markdown_files(dir, &expected_md_files);
    }

    let mut llms = String::new();
    llms.push_str("# Monoxus\n\n");
    llms.push_str("> Headless, accessible, composable UI primitives for Dioxus on Web and Blitz Native.\n\n");

    llms.push_str("## Overview\n\n");
    for doc in docs.iter().filter(|d| d.section == "overview") {
        llms.push_str(&format!(
            "- [{}](/docs/overview/{}.md): {}\n",
            doc.title, doc.slug, doc.description
        ));
    }

    llms.push_str("\n## Guides\n\n");
    for doc in docs.iter().filter(|d| d.section == "guides") {
        llms.push_str(&format!(
            "- [{}](/docs/guides/{}.md): {}\n",
            doc.title, doc.slug, doc.description
        ));
    }

    llms.push_str("\n## Components\n\n");
    for comp in api_schema::all_component_docs() {
        llms.push_str(&format!(
            "- [{}](/docs/components/{}.md): {}\n",
            comp.title, comp.slug, comp.description
        ));
    }

    write_if_changed(&public_dir.join("llms.txt"), &llms);

    let mut json = String::from("[\n");
    let mut first = true;
    for doc in docs {
        if !first {
            json.push_str(",\n");
        }
        first = false;
        let path = format!("/docs/{}/{}", doc.section, doc.slug);
        let section_label = if doc.section == "overview" {
            "Overview"
        } else if doc.section == "guides" {
            "Guides"
        } else {
            &doc.section
        };
        json.push_str(&format!(
            "  {{\"title\": {}, \"description\": {}, \"section\": {}, \"path\": {}, \"keywords\": {}}}",
            json_escape(&doc.title),
            json_escape(&doc.description),
            json_escape(section_label),
            json_escape(&path),
            json_escape(&doc.keywords),
        ));
    }
    for comp in api_schema::all_component_docs() {
        if !first {
            json.push_str(",\n");
        }
        first = false;
        let path = format!("/docs/components/{}", comp.slug);
        json.push_str(&format!(
            "  {{\"title\": {}, \"description\": {}, \"section\": \"Components\", \"path\": {}, \"keywords\": {}}}",
            json_escape(comp.title),
            json_escape(comp.description),
            json_escape(&path),
            json_escape(comp.keywords),
        ));
    }
    json.push_str("\n]\n");

    write_if_changed(&public_dir.join("search-index.json"), &json);

    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let mut push_url = |path: &str| {
        let loc = format!("https://monoxus.com{path}");
        sitemap.push_str(&format!("  <url><loc>{}</loc></url>\n", html_escape(&loc)));
    };
    push_url("/");
    for doc in docs.iter().filter(|d| d.section == "overview") {
        push_url(&format!("/docs/overview/{}", doc.slug));
    }
    for doc in docs.iter().filter(|d| d.section == "guides") {
        push_url(&format!("/docs/guides/{}", doc.slug));
    }
    for comp in api_schema::all_component_docs() {
        push_url(&format!("/docs/components/{}", comp.slug));
    }
    sitemap.push_str("</urlset>\n");
    write_if_changed(&public_dir.join("sitemap.xml"), &sitemap);

    let robots = "User-agent: *\nAllow: /\n\nSitemap: https://monoxus.com/sitemap.xml\n";
    write_if_changed(&public_dir.join("robots.txt"), robots);
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn highlight_language(lang: Language, code: &str) -> String {
    let lines = BuiltinHighlighter.highlight_code(lang, code);
    let mut out = String::with_capacity(code.len() * 2);
    for (idx, spans) in lines.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str(&render_html_spans(spans));
    }
    out
}

fn highlight_code(lang: &str, code: &str) -> String {
    let lang_token = lang
        .split(|c: char| c.is_ascii_whitespace() || c == ',')
        .next()
        .unwrap_or("");
    highlight_language(Language::parse(lang_token), code)
}
