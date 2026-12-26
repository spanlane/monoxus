use std::collections::BTreeSet;

use monoxus_site::stories::all_stories;
use storybooxus::StoryContext;

// ---------------------------------------------------------------------------
// 4. Canonical Story Snippets Parity Guard (`src/stories/snippets/<slug>.rs`)
// ---------------------------------------------------------------------------

#[test]
fn canonical_story_snippets_match_headless_codegen() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let snippets_dir = manifest_dir.join("src").join("stories").join("snippets");
    let update = std::env::var("UPDATE_STORY_SNIPPETS").ok().as_deref() == Some("1");

    let mut checked = 0usize;
    let mut seen_components = BTreeSet::new();
    for s in all_stories() {
        let comp = s.meta().component_name;
        if !seen_components.insert(comp) {
            continue;
        }
        let comp_slug = comp.to_ascii_lowercase().replace(' ', "-");
        assert_eq!(
            s.slug(),
            comp_slug,
            "first story for {comp} must be default slug {comp_slug}"
        );
        let expected = StoryContext::headless(s.instantiate()).render_codegen(None, false);
        let snippet_path = snippets_dir.join(format!("{comp_slug}.rs"));
        if update {
            std::fs::create_dir_all(&snippets_dir).expect("create src/stories/snippets");
            std::fs::write(&snippet_path, &expected)
                .unwrap_or_else(|e| panic!("write {}: {e}", snippet_path.display()));
        }
        assert!(
            snippet_path.exists(),
            "missing canonical story snippet {} (run UPDATE_STORY_SNIPPETS=1 cargo test --features server --test story_verify_test canonical_story_snippets_match_headless_codegen)",
            snippet_path.display()
        );
        let actual = std::fs::read_to_string(&snippet_path)
            .unwrap_or_else(|e| panic!("read {}: {e}", snippet_path.display()));
        assert_eq!(
            actual, expected,
            "canonical story snippet {} drifted from StoryContext::render_codegen(None, false) (run UPDATE_STORY_SNIPPETS=1 to regenerate)",
            snippet_path.display()
        );
        checked += 1;
    }
    assert!(checked >= 3, "expected at least 3 pilot story snippets");
}
