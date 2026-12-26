//! Shared runtime syntax highlighter backed by `syntax-highlight`, emitting
//! `.hl-*` span tokens matching `site/build.rs` and `site/assets/input.css`.

use syntax_highlight::{BuiltinHighlighter, CodeHighlighter, Language, render_html_spans};

/// Highlights `src` in `lang` into HTML `<span>` markup using `.hl-*` CSS classes
/// with full HTML escaping.
pub fn highlight_code(lang: Language, src: &str) -> String {
    let lines = BuiltinHighlighter.highlight_code(lang, src);
    let mut out = String::with_capacity(src.len() * 2);
    for (idx, spans) in lines.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str(&render_html_spans(spans));
    }
    out
}

/// Highlights Rust / Dioxus RSX source into HTML spans using `.hl-kw`, `.hl-ty`,
/// `.hl-str`, `.hl-cm`, `.hl-fn`, `.hl-mac`, `.hl-num`, and `.hl-attr` classes.
pub fn highlight_rust(src: &str) -> String {
    highlight_code(Language::Rust, src)
}

#[cfg(test)]
mod tests {
    use super::{highlight_code, highlight_rust};
    use syntax_highlight::{Language, TokenKind};

    #[test]
    fn highlights_rust_and_rsx_tokens_and_escapes_html() {
        let src = r#"#[component]
pub fn Demo(open: bool) -> Element {
    // Escapes <script> & "quotes"
    let count: usize = 42;
    rsx! {
        Dialog {
            open,
            Dialog::Trigger { "Open <dialog>" }
        }
    }
}"#;
        let html = highlight_rust(src);
        assert!(html.contains("<span class=\"hl-attr\">#[component]</span>"));
        assert!(html.contains("<span class=\"hl-kw\">pub</span>"));
        assert!(html.contains("<span class=\"hl-kw\">fn</span>"));
        assert!(html.contains("<span class=\"hl-ty\">Element</span>"));
        assert!(html.contains("<span class=\"hl-ty\">bool</span>"));
        assert!(html.contains("<span class=\"hl-ty\">usize</span>"));
        assert!(html.contains("<span class=\"hl-num\">42</span>"));
        assert!(html.contains("<span class=\"hl-mac\">rsx!</span>"));
        assert!(html.contains("<span class=\"hl-ty\">Dialog</span>"));
        assert!(html.contains("<span class=\"hl-str\">&quot;Open &lt;dialog&gt;&quot;</span>"));
        assert!(
            html.contains(
                "<span class=\"hl-cm\">// Escapes &lt;script&gt; &amp; &quot;quotes&quot;</span>"
            )
        );
        assert!(!html.contains("<script>"));
    }

    #[test]
    fn highlights_multiline_rust_block_comments_and_raw_strings() {
        let src = "/* line 1\n   line 2 */\nlet raw = r#\"hello <world>\"#;";
        let html = highlight_rust(src);
        assert!(html.contains("<span class=\"hl-cm\">/* line 1</span>\n<span class=\"hl-cm\">   line 2 */</span>"));
        assert!(html.contains("<span class=\"hl-str\">r#&quot;hello &lt;world&gt;&quot;#</span>"));
    }

    #[test]
    fn highlights_toml_tokens() {
        let src = "# Monoxus dependency\n[dependencies]\nmonoxus = { version = \"0.1.0\", default-features = false, count = 3 }";
        let html = highlight_code(Language::Toml, src);
        assert!(html.contains("<span class=\"hl-cm\"># Monoxus dependency</span>"));
        assert!(html.contains("<span class=\"hl-ty\">[dependencies]</span>"));
        assert!(html.contains("<span class=\"hl-attr\">monoxus </span>"));
        assert!(html.contains("<span class=\"hl-str\">&quot;0.1.0&quot;</span>"));
        assert!(html.contains("<span class=\"hl-kw\">false</span>"));
        assert!(html.contains("<span class=\"hl-num\">3</span>"));
    }

    #[test]
    fn highlights_css_tokens() {
        let src = "/* state hook */\n@theme inline {\n  --color-accent: #4078f2;\n}\n[data-state=\"open\"] {\n  opacity: 0.5;\n}";
        let html = highlight_code(Language::Css, src);
        assert!(html.contains("<span class=\"hl-cm\">/* state hook */</span>"));
        assert!(html.contains("<span class=\"hl-kw\">@theme</span>"));
        assert!(html.contains("<span class=\"hl-ty\">--color-accent</span>"));
        assert!(html.contains("<span class=\"hl-num\">#4078f2</span>"));
        assert!(html.contains("<span class=\"hl-attr\">[data-state=&quot;open&quot;]</span>"));
        assert!(html.contains("<span class=\"hl-attr\">opacity</span>"));
        assert!(html.contains("<span class=\"hl-num\">0.5</span>"));
    }

    #[test]
    fn highlights_bash_tokens() {
        let src = "# Build native target\ncargo build --features \"native\"";
        let html = highlight_code(Language::Bash, src);
        assert!(html.contains("<span class=\"hl-cm\"># Build native target</span>"));
        assert!(html.contains("<span class=\"hl-fn\">cargo</span>"));
        assert!(html.contains("<span class=\"hl-attr\">--features</span>"));
        assert!(html.contains("<span class=\"hl-str\">&quot;native&quot;</span>"));
    }

    #[test]
    fn highlights_diff_and_all_token_classes_exist_in_input_css() {
        let diff = "+added line\n-removed line\n context";
        let html = highlight_code(Language::Diff, diff);
        assert!(html.contains("<span class=\"hl-diff-add\">+added line</span>"));
        assert!(html.contains("<span class=\"hl-diff-del\">-removed line</span>"));

        let css = include_str!("../assets/input.css");
        for kind in [
            TokenKind::Keyword,
            TokenKind::Type,
            TokenKind::String,
            TokenKind::Comment,
            TokenKind::Function,
            TokenKind::Macro,
            TokenKind::Number,
            TokenKind::Attribute,
            TokenKind::DiffAdd,
            TokenKind::DiffDel,
        ] {
            let cls = kind.css_class().expect("styled token kind has css class");
            let selector = format!(".{cls}");
            assert!(
                css.contains(&selector),
                "assets/input.css is missing `{selector}` rule for {kind:?}"
            );
        }
    }
}
