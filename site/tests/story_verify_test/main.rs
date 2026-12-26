mod catalog;
mod coverage;
mod golden;
mod runtime_state;
mod snippets;
mod static_guards;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use monoxus_site::stories::find_story;

pub(crate) fn story(slug: &str) -> storybooxus::ErasedStory {
    find_story(slug).unwrap_or_else(|| panic!("story {slug} not registered"))
}

fn collect_declared_mods(source: &str) -> BTreeSet<String> {
    let mut mods = BTreeSet::new();
    for line in source.lines() {
        let trimmed = line.trim();
        let rest = trimmed
            .strip_prefix("pub(crate) mod ")
            .or_else(|| trimmed.strip_prefix("pub(super) mod "))
            .or_else(|| trimmed.strip_prefix("pub mod "))
            .or_else(|| trimmed.strip_prefix("mod "));
        if let Some(rest) = rest
            && let Some(name) = rest.strip_suffix(';')
        {
            mods.insert(name.trim().to_string());
        }
    }
    mods
}

fn assert_dir_mods_included(dir: &Path, parent_file_name: &str) {
    let parent_path = dir.join(parent_file_name);
    let parent_src = fs::read_to_string(&parent_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", parent_path.display()));
    let declared = collect_declared_mods(&parent_src);

    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("failed to read dir {}: {e}", dir.display()))
        .map(|entry| entry.expect("dir entry"))
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            let mod_rs = path.join("mod.rs");
            assert!(
                mod_rs.is_file(),
                "subdirectory {} under {} is missing mod.rs",
                path.display(),
                dir.display()
            );
            assert!(
                declared.contains(&name),
                "orphaned submodule directory {}: missing `mod {name};` in {}",
                path.display(),
                parent_path.display()
            );
            assert_dir_mods_included(&path, "mod.rs");
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            if name == parent_file_name {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .expect("valid utf-8 stem");
            assert!(
                declared.contains(stem),
                "orphaned test file {}: missing `mod {stem};` in {}",
                path.display(),
                parent_path.display()
            );
        }
    }
}

#[test]
fn all_test_files_are_included() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cargo_toml = fs::read_to_string(manifest_dir.join("Cargo.toml"))
        .expect("read site/Cargo.toml");
    assert!(
        cargo_toml.lines().any(|l| l.trim() == "autotests = false"),
        "site/Cargo.toml must declare `autotests = false` under [package]"
    );

    let tests_dir = manifest_dir.join("tests");
    let mut entries: Vec<_> = fs::read_dir(&tests_dir)
        .expect("read site/tests")
        .map(|e| e.expect("dir entry"))
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "fixtures" {
            continue;
        }
        if path.is_dir() {
            let main_rs = path.join("main.rs");
            assert!(
                main_rs.is_file(),
                "test harness directory {} must contain main.rs",
                path.display()
            );
            let expected_path = format!(r#"path = "tests/{name}/main.rs""#);
            assert!(
                cargo_toml.contains(&expected_path),
                "site/Cargo.toml missing [[test]] entry with {expected_path}"
            );
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            let expected_path = format!(r#"path = "tests/{name}""#);
            assert!(
                cargo_toml.contains(&expected_path),
                "site/Cargo.toml missing [[test]] entry with {expected_path}"
            );
        }
    }

    assert_dir_mods_included(&tests_dir.join("story_verify_test"), "main.rs");
}

fn check_hygiene_and_loc_recursive(dir: &Path, max_loc: usize) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("failed to read dir {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry"))
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&name)
            .to_ascii_lowercase();

        for forbidden_prefix in ["stage", "phase", "wave", "step"] {
            assert!(
                !stem.starts_with(forbidden_prefix),
                "chronological test module name forbidden: {}",
                path.display()
            );
        }

        if path.is_dir() {
            check_hygiene_and_loc_recursive(&path, max_loc);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            let content = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
            let loc = content.lines().count();
            assert!(
                loc <= max_loc,
                "test file {} has {loc} LoC, exceeding {max_loc}-LoC ceiling",
                path.display()
            );
        }
    }
}

#[test]
fn story_verify_files_respect_hygiene_and_loc_ceiling() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("story_verify_test");
    check_hygiene_and_loc_recursive(&root, 800);
}
