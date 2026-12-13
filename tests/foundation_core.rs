#[allow(dead_code)]
mod common;

#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "fixtures/scenarios/collapsible.rs"]
pub(crate) mod playground_collapsible;

#[cfg(feature = "native")]
mod playground_fixtures {
    pub(crate) use super::playground_collapsible;
}

mod auto_id_test;
mod disclosure_dimensions_test;
mod form_hidden_input_test;
mod foundation_phase_2_4_handoff;
mod foundation_phase_3_7_handoff;
mod namespace_api_test;
mod overlay_presence_phase_3_7_step_4;
mod portal_parity_test;
mod roving_focus_test;
mod stage2_change_agent_diag_test;
mod stage2_handles_config_ux_test;
mod z_index_hoisting_test;

#[cfg(feature = "native")]
mod native_harness_test;
#[cfg(feature = "native")]
mod native_merge_props_child_test;
#[cfg(feature = "native")]
mod native_presence_exit_test;

#[test]
fn all_test_files_are_included() {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::path::{Path, PathBuf};

    const DOMAIN_HARNESSES: &[&str] = &[
        "datetime.rs",
        "forms_inputs.rs",
        "foundation_core.rs",
        "menus_select.rs",
        "navigation_disclosure.rs",
        "overlays.rs",
    ];

    fn collect_mod_roots(dir: &Path, output: &mut BTreeSet<PathBuf>) {
        for entry in fs::read_dir(dir).expect("read test directory") {
            let entry = entry.expect("read test entry");
            let path = entry.path();
            if path.is_dir() {
                let name = entry.file_name();
                if name == "common" || name == "fixtures" || name == "gui" {
                    continue;
                }
                collect_mod_roots(&path, output);
            } else if entry.file_name() == "mod.rs" {
                output.insert(path);
            }
        }
    }

    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cargo_toml =
        fs::read_to_string(manifest_dir.join("Cargo.toml")).expect("read Cargo.toml");
    let tests_dir = manifest_dir.join("tests");

    let mut registered_modules: BTreeMap<String, String> = BTreeMap::new();
    for harness in DOMAIN_HARNESSES {
        let expected_path_decl = format!("path = \"tests/{harness}\"");
        assert!(
            cargo_toml.contains(&expected_path_decl),
            "Cargo.toml must declare [[test]] with {expected_path_decl}"
        );

        let content = fs::read_to_string(tests_dir.join(harness))
            .unwrap_or_else(|err| panic!("read domain harness tests/{harness}: {err}"));
        for line in content.lines() {
            let trimmed = line.trim();
            let Some(rest) = trimmed.strip_prefix("mod ") else {
                continue;
            };
            let Some(module_name) = rest.strip_suffix(';') else {
                continue;
            };
            if module_name == "common" || module_name.starts_with("playground_") {
                continue;
            }
            if let Some(previous_harness) =
                registered_modules.insert(module_name.to_string(), (*harness).to_string())
            {
                panic!(
                    "duplicate test module registration `{module_name}` in both tests/{previous_harness} and tests/{harness}"
                );
            }
        }
    }

    let domain_harness_set: BTreeSet<&str> = DOMAIN_HARNESSES.iter().copied().collect();
    let actual_root_modules: BTreeSet<String> = fs::read_dir(&tests_dir)
        .expect("read tests directory")
        .map(|entry| entry.expect("read test entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .filter_map(|path| {
            let file_name = path.file_name()?.to_str()?;
            if domain_harness_set.contains(file_name) || file_name == "standalone_asset_test.rs" {
                return None;
            }
            Some(path.file_stem()?.to_str()?.to_string())
        })
        .collect();

    let mut raw_suite_roots = BTreeSet::new();
    collect_mod_roots(&tests_dir, &mut raw_suite_roots);
    let actual_suite_modules: BTreeSet<String> = raw_suite_roots
        .into_iter()
        .map(|path| {
            let rel = path.strip_prefix(&tests_dir).unwrap();
            assert_eq!(
                rel.components().count(),
                2,
                "nested suite mod.rs outside top-level suite dir: {}",
                rel.display()
            );
            rel.parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .to_string()
        })
        .collect();

    let expected_modules: BTreeSet<String> = actual_root_modules
        .union(&actual_suite_modules)
        .cloned()
        .collect();
    let actual_registered: BTreeSet<String> = registered_modules.keys().cloned().collect();

    assert_eq!(
        actual_registered, expected_modules,
        "every top-level test file and suite mod.rs must be registered in exactly one domain harness"
    );
}

#[test]
fn all_primitives_have_gui_test_manifests() {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    const PRIMITIVES: &[&str] = &[
        "accessible_icon",
        "accordion",
        "alert_dialog",
        "aspect_ratio",
        "avatar",
        "button",
        "calendar",
        "carousel",
        "checkbox",
        "collapsible",
        "combobox",
        "command",
        "context_menu",
        "date_field",
        "date_picker",
        "date_range_field",
        "date_range_picker",
        "dialog",
        "drawer",
        "dropdown_menu",
        "field",
        "hover_card",
        "label",
        "menubar",
        "meter",
        "navigation_menu",
        "pagination",
        "pin_input",
        "popover",
        "progress",
        "radio_group",
        "range_calendar",
        "rating_group",
        "resizable",
        "scroll_area",
        "select",
        "separator",
        "slider",
        "switch",
        "tabs",
        "time_field",
        "time_range_field",
        "toast",
        "toggle",
        "toggle_group",
        "toolbar",
        "tooltip",
        "visually_hidden",
    ];

    let expected_primitives: BTreeSet<_> = PRIMITIVES.iter().map(PathBuf::from).collect();
    assert_eq!(
        expected_primitives.len(),
        48,
        "the primitive coverage guard must enumerate all 48 standalone primitives"
    );

    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates_dir = manifest_dir.join("crates");
    let mut dom_crate_srcs: Vec<PathBuf> = fs::read_dir(&crates_dir)
        .expect("read crates directory")
        .map(|entry| entry.expect("read crates entry").path())
        .filter(|path| {
            path.is_dir()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("monoxus-dom-"))
        })
        .map(|path| path.join("src"))
        .collect();
    dom_crate_srcs.sort();
    assert_eq!(
        dom_crate_srcs.len(),
        8,
        "expected all 8 monoxus-dom-* sub-crates under crates/"
    );

    let mut actual_primitives = BTreeSet::new();
    for src_dir in &dom_crate_srcs {
        for entry in fs::read_dir(src_dir).expect("read sub-crate source directory") {
            let entry = entry.expect("read sub-crate source entry");
            let path = entry.path();
            let name: PathBuf = entry.file_name().into();
            let primitive = if path.is_dir() {
                if name == Path::new("agent")
                    || name == Path::new("compat")
                    || name == Path::new("foundation")
                    || name == Path::new("menu")
                {
                    None
                } else {
                    Some(name)
                }
            } else if path.is_file()
                && path.extension().is_some_and(|extension| extension == "rs")
                && name != Path::new("lib.rs")
                && name != Path::new("namespaces.rs")
            {
                Some(path.file_stem().unwrap().into())
            } else {
                None
            };
            if let Some(primitive) = primitive {
                assert!(
                    actual_primitives.insert(primitive.clone()),
                    "duplicate primitive module {:?} found across monoxus-dom-* crates",
                    primitive
                );
            }
        }
    }
    assert_eq!(
        actual_primitives, expected_primitives,
        "the GUI manifest registry must exactly cover all primitive modules across monoxus-dom-*"
    );

    let facade_lib_rs =
        fs::read_to_string(manifest_dir.join("src").join("lib.rs")).expect("read root src/lib.rs");
    let facade_tokens: BTreeSet<&str> = facade_lib_rs
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| {
            line.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
                .filter(|tok| !tok.is_empty())
        })
        .collect();
    let missing_reexports: Vec<&str> = PRIMITIVES
        .iter()
        .copied()
        .filter(|prim| !facade_tokens.contains(prim))
        .collect();
    assert!(
        missing_reexports.is_empty(),
        "root src/lib.rs must re-export all 48 primitives; missing: {missing_reexports:?}"
    );

    let gui_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("gui");
    if !gui_dir.is_dir() {
        return;
    }
    let mut manifest_primitives = BTreeSet::new();
    let mut unregistered_non_manifest_dirs = BTreeSet::new();
    for entry in fs::read_dir(&gui_dir).expect("read GUI test directory") {
        let entry = entry.expect("read test entry");
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let name: PathBuf = entry.file_name().into();
        if path.join("manifest.toml").is_file() {
            manifest_primitives.insert(name);
        } else if !expected_primitives.contains(&name) {
            unregistered_non_manifest_dirs.insert(name);
        }
    }
    assert_eq!(
        manifest_primitives, expected_primitives,
        "every primitive must have exactly one direct GUI test manifest directory"
    );
    assert!(
        unregistered_non_manifest_dirs.is_empty(),
        "every direct tests/gui subdirectory must be registered: {unregistered_non_manifest_dirs:?}"
    );
}
