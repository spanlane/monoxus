#[allow(dead_code)]
#[path = "../common/mod.rs"]
mod common;

#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "../fixtures/scenarios/collapsible.rs"]
pub(crate) mod playground_collapsible;

#[cfg(feature = "native")]
mod playground_fixtures {
    pub(crate) use super::playground_collapsible;
}

mod agent;
mod auto_id;
mod change_events_test;
#[cfg(feature = "native")]
mod composition;
mod config_test;
mod conformance_guard_test;
mod contracts_test;
mod diagnostics_test;
mod disclosure_dimensions_test;
mod form_hidden_input_test;
#[cfg(feature = "native")]
mod harness_test;
mod namespace_api_test;
mod portal;
mod presence;
mod props_hygiene_test;
mod roving_focus_test;
mod z_index_hoisting_test;

#[test]
fn all_test_files_are_included() {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    const DOMAIN_HARNESSES: &[&str] = &[
        "datetime",
        "forms_inputs",
        "foundation_core",
        "menus_select",
        "navigation_disclosure",
        "overlays",
    ];
    const ALLOWED_ROOT_SUPPORT_DIRS: &[&str] = &["common", "fixtures", "gui"];

    fn parse_mod_declarations(content: &str) -> BTreeSet<String> {
        let mut mods = BTreeSet::new();
        for line in content.lines() {
            let trimmed = line.trim();
            let rest = trimmed
                .strip_prefix("pub(crate) mod ")
                .or_else(|| trimmed.strip_prefix("pub(super) mod "))
                .or_else(|| trimmed.strip_prefix("pub mod "))
                .or_else(|| trimmed.strip_prefix("mod "));
            let Some(rest) = rest else {
                continue;
            };
            let Some(module_name) = rest.strip_suffix(';') else {
                continue;
            };
            if module_name == "common" || module_name.starts_with("playground_") {
                continue;
            }
            assert!(
                mods.insert(module_name.to_string()),
                "duplicate mod declaration `{module_name}`"
            );
        }
        mods
    }

    fn verify_dir_recursive(dir: &Path, entry_file: &str, rel_label: &str) {
        let entry_path = dir.join(entry_file);
        let content = fs::read_to_string(&entry_path)
            .unwrap_or_else(|err| panic!("read {rel_label}/{entry_file}: {err}"));
        let declared = parse_mod_declarations(&content);

        let mut expected = BTreeSet::new();
        let mut subdirs = Vec::new();

        for entry in fs::read_dir(dir).unwrap_or_else(|err| panic!("read {rel_label}: {err}")) {
            let entry = entry.expect("read test entry");
            let path = entry.path();
            let file_name = entry
                .file_name()
                .to_str()
                .unwrap_or_else(|| panic!("non-utf8 entry in {rel_label}"))
                .to_string();
            if path.is_dir() {
                let sub_mod = path.join("mod.rs");
                assert!(
                    sub_mod.is_file(),
                    "subdirectory {rel_label}/{file_name} must contain mod.rs"
                );
                expected.insert(file_name.clone());
                subdirs.push((path, format!("{rel_label}/{file_name}")));
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                if file_name == entry_file {
                    continue;
                }
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_else(|| panic!("non-utf8 stem in {rel_label}"))
                    .to_string();
                expected.insert(stem);
            }
        }

        assert_eq!(
            declared, expected,
            "{rel_label}/{entry_file} mod declarations must match sibling .rs files and child mod.rs dirs 1:1"
        );

        subdirs.sort();
        for (subdir_path, subdir_label) in subdirs {
            verify_dir_recursive(&subdir_path, "mod.rs", &subdir_label);
        }
    }

    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cargo_toml =
        fs::read_to_string(manifest_dir.join("Cargo.toml")).expect("read Cargo.toml");
    let tests_dir = manifest_dir.join("tests");

    assert!(
        cargo_toml.contains("path = \"tests/standalone_asset_test.rs\""),
        "Cargo.toml must declare [[test]] with path = \"tests/standalone_asset_test.rs\""
    );

    for domain in DOMAIN_HARNESSES {
        let expected_path_decl = format!("path = \"tests/{domain}/main.rs\"");
        assert!(
            cargo_toml.contains(&expected_path_decl),
            "Cargo.toml must declare [[test]] with {expected_path_decl}"
        );
    }

    let expected_root_dirs: BTreeSet<&str> = DOMAIN_HARNESSES
        .iter()
        .chain(ALLOWED_ROOT_SUPPORT_DIRS.iter())
        .copied()
        .collect();
    let mut actual_root_dirs = BTreeSet::new();
    let mut actual_root_rs_files = BTreeSet::new();

    for entry in fs::read_dir(&tests_dir).expect("read tests directory") {
        let entry = entry.expect("read test entry");
        let path = entry.path();
        let name = entry
            .file_name()
            .to_str()
            .expect("non-utf8 entry in tests/")
            .to_string();
        if path.is_dir() {
            actual_root_dirs.insert(name);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            actual_root_rs_files.insert(name);
        }
    }

    assert_eq!(
        actual_root_rs_files,
        BTreeSet::from(["standalone_asset_test.rs".to_string()]),
        "tests/ root must contain only standalone_asset_test.rs (zero stray root test files)"
    );
    assert_eq!(
        actual_root_dirs,
        expected_root_dirs
            .iter()
            .map(|s| (*s).to_string())
            .collect::<BTreeSet<_>>(),
        "tests/ root directories must be strictly the 6 domain dirs + common, fixtures, gui"
    );

    for domain in DOMAIN_HARNESSES {
        verify_dir_recursive(&tests_dir.join(domain), "main.rs", &format!("tests/{domain}"));
    }
}

#[test]
fn no_chronological_or_catchall_test_files() {
    use std::fs;
    use std::path::Path;

    const DOMAIN_HARNESSES: &[&str] = &[
        "datetime",
        "forms_inputs",
        "foundation_core",
        "menus_select",
        "navigation_disclosure",
        "overlays",
    ];

    fn has_banned_segment(name: &str) -> Option<&'static str> {
        let lower = name.to_ascii_lowercase();
        if lower.starts_with("native_") {
            return Some("native_");
        }
        if lower.ends_with("_handoff") {
            return Some("_handoff");
        }
        if lower.starts_with("phase_") || lower.contains("_phase_") {
            return Some("phase_");
        }
        for (prefix, label) in [
            ("stage", "stage<N>"),
            ("wave", "wave<N>"),
            ("step_", "step_<N>"),
        ] {
            for (idx, _) in lower.match_indices(prefix) {
                let at_boundary = idx == 0 || lower.as_bytes()[idx - 1] == b'_';
                let after = &lower[idx + prefix.len()..];
                if at_boundary && after.as_bytes().first().is_some_and(u8::is_ascii_digit) {
                    return Some(label);
                }
            }
        }
        None
    }

    fn walk(dir: &Path, tests_dir: &Path, violations: &mut Vec<String>) {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .unwrap_or_else(|err| panic!("read {}: {err}", dir.display()))
            .map(|e| e.expect("read entry").path())
            .collect();
        entries.sort();
        for path in entries {
            let rel = path.strip_prefix(tests_dir).unwrap_or(&path);
            if path.is_dir() {
                if let Some(dir_name) = path.file_name().and_then(|n| n.to_str())
                    && let Some(reason) = has_banned_segment(dir_name)
                {
                    violations.push(format!("tests/{} (matched `{reason}`)", rel.display()));
                }
                walk(&path, tests_dir, violations);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
                && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
                && let Some(reason) = has_banned_segment(stem)
            {
                violations.push(format!("tests/{} (matched `{reason}`)", rel.display()));
            }
        }
    }

    let tests_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut violations = Vec::new();
    for domain in DOMAIN_HARNESSES {
        walk(&tests_dir.join(domain), &tests_dir, &mut violations);
    }

    assert!(
        violations.is_empty(),
        "chronological or host-split catch-all test files/dirs are forbidden:\n{}",
        violations.join("\n")
    );
}

#[test]
fn test_files_respect_loc_ceiling() {
    use std::fs;
    use std::path::Path;

    const MAX_TEST_FILE_LOC: usize = 1_000;
    const LOC_CEILING_ALLOWLIST: &[&str] = &[];
    const DOMAIN_HARNESSES: &[&str] = &[
        "datetime",
        "forms_inputs",
        "foundation_core",
        "menus_select",
        "navigation_disclosure",
        "overlays",
    ];

    let tests_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut rs_files = Vec::new();
    for domain in DOMAIN_HARNESSES {
        collect_rs_files(&tests_dir.join(domain), &mut rs_files);
    }
    rs_files.sort();
    assert!(!rs_files.is_empty(), "expected domain test .rs files");

    let mut violations = Vec::new();
    for path in rs_files {
        let rel = path
            .strip_prefix(&tests_dir)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if LOC_CEILING_ALLOWLIST.contains(&rel.as_str()) {
            continue;
        }
        let loc = fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("read tests/{rel}: {err}"))
            .lines()
            .count();
        if loc > MAX_TEST_FILE_LOC {
            violations.push(format!(
                "tests/{rel}: {loc} LoC exceeds {MAX_TEST_FILE_LOC}-LoC ceiling"
            ));
        }
    }

    assert!(
        violations.is_empty(),
        "every domain test file must stay <= {MAX_TEST_FILE_LOC} LoC:\n{}",
        violations.join("\n")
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
        "field",
        "label",
        "menu",
        "menubar",
        "meter",
        "navigation_menu",
        "otp_field",
        "pagination",
        "popover",
        "preview_card",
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

fn collect_rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn monoxus_core_has_zero_host_substrate_leakage() {
    use std::fs;
    use std::path::Path;

    let core_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("crates")
        .join("monoxus-core");
    let forbidden_tokens = [
        "oxidase",
        "web_sys",
        "web-sys",
        "futures_timer",
        "futures-timer",
        "graphics_ui_dioxus",
        "graphics-ui-dioxus",
        "WidgetId",
        "PortalTeleportedSignal",
        "HiddenFormInput",
        "CanvasPointerDownGuard",
        "CanvasPointerUpGuard",
        "CanvasTimerGuard",
        "CanvasViewportGuard",
        "FloatingOverlayRegistration",
        "UiHostBridge",
        "js_sys",
        "wasm_bindgen",
    ];

    let mut violations = Vec::new();

    let cargo_toml_path = core_dir.join("Cargo.toml");
    let cargo_toml = fs::read_to_string(&cargo_toml_path).expect("read monoxus-core Cargo.toml");
    for (idx, line) in cargo_toml.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        for token in forbidden_tokens {
            if line.contains(token) {
                violations.push(format!(
                    "crates/monoxus-core/Cargo.toml:{}: forbidden host token `{token}`",
                    idx + 1
                ));
            }
        }
    }

    let mut rs_files = Vec::new();
    collect_rs_files(&core_dir.join("src"), &mut rs_files);
    rs_files.sort();
    assert!(!rs_files.is_empty(), "monoxus-core/src must contain .rs files");

    for file in rs_files {
        let contents = fs::read_to_string(&file).expect("read monoxus-core source file");
        let rel = file
            .strip_prefix(Path::new(env!("CARGO_MANIFEST_DIR")))
            .unwrap_or(&file);
        for (idx, line) in contents.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            for token in forbidden_tokens {
                if line.contains(token) {
                    violations.push(format!(
                        "{}:{}: forbidden host substrate token `{token}`",
                        rel.display(),
                        idx + 1
                    ));
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "monoxus-core must remain 100% host-substrate free:\n{}",
        violations.join("\n")
    );
}

#[test]
fn dom_overlay_crates_use_monoxus_core_ssot() {
    use std::fs;
    use std::path::Path;

    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates_dir = manifest_dir.join("crates");

    let forbidden_defs = [
        "struct CancellableDelay",
        "struct GraceCorridorHandle",
        "SHARED_FOCUS_HISTORY",
        "struct OverlayBranchContext",
        "struct OverlayEscapeGuardRegistry",
        "struct PresenceHandle",
        "struct PickerRuntimeCore",
        "struct DatePickerRuntime",
        "struct DateRangePickerRuntime",
        "struct FloatingHandle",
        "struct FloatingMonitorSpec",
        "struct OverlayHoverBridge",
        "struct OverlayHoverTreeContext",
        "struct ParentHoverBridge",
        "struct ScrollAreaRuntime",
        "struct HideDelayTimer",
        "struct FieldControlHandle",
        "struct DialogRuntimeState",
        "struct DrawerRuntimeState",
        "struct PopoverRuntimeState",
        "struct PreviewCardRuntimeState",
        "struct TooltipProviderRuntimeState",
        "struct TooltipRuntimeState",
        "struct MenuRootContext",
        "struct MenuSurfaceRuntime",
        "struct MenubarRuntimeContext",
        "struct SelectRuntimeState",
        "struct ComboboxRuntimeState",
        "struct NavigationMenuContext",
    ];
    let forbidden_raw_timers = ["futures_timer::Delay", "Delay::new"];
    let pointer_stream_runtime_allowlist = [
        "crates/monoxus-dom-navigation/src/carousel/runtime.rs",
        "crates/monoxus-dom-navigation/src/resizable/runtime.rs",
    ];
    let non_foundation_dom_crates = [
        "monoxus-dom-overlays-core",
        "monoxus-dom-overlays",
        "monoxus-dom-menus",
        "monoxus-dom-select",
        "monoxus-dom-forms",
        "monoxus-dom-navigation",
        "monoxus-dom-datetime",
    ];
    let required_core_delegation_files = [
        "crates/monoxus-dom-foundation/src/foundation/overlay/floating.rs",
        "crates/monoxus-dom-overlays-core/src/dialog/runtime.rs",
        "crates/monoxus-dom-overlays-core/src/alert_dialog.rs",
        "crates/monoxus-dom-overlays/src/drawer/runtime.rs",
        "crates/monoxus-dom-overlays-core/src/popover/runtime.rs",
        "crates/monoxus-dom-overlays/src/preview_card/runtime.rs",
        "crates/monoxus-dom-overlays/src/tooltip/runtime.rs",
        "crates/monoxus-dom-menus/src/menu/runtime.rs",
        "crates/monoxus-dom-menus/src/menubar/runtime.rs",
        "crates/monoxus-dom-select/src/select/runtime.rs",
        "crates/monoxus-dom-select/src/combobox/runtime.rs",
        "crates/monoxus-dom-navigation/src/navigation_menu/runtime.rs",
        "crates/monoxus-dom-overlays/src/toast/runtime.rs",
        "crates/monoxus-dom-navigation/src/scroll_area/runtime.rs",
        "crates/monoxus-dom-forms/src/field/runtime.rs",
        "crates/monoxus-dom-forms/src/button.rs",
    ];

    let mut targets = Vec::new();
    let foundation_overlay_dir = crates_dir
        .join("monoxus-dom-foundation")
        .join("src")
        .join("foundation")
        .join("overlay");
    for name in [
        "grace.rs",
        "focus.rs",
        "dismiss.rs",
        "presence.rs",
        "floating.rs",
        "mod.rs",
    ] {
        targets.push(foundation_overlay_dir.join(name));
    }

    for crate_name in non_foundation_dom_crates {
        collect_rs_files(&crates_dir.join(crate_name).join("src"), &mut targets);
    }
    targets.sort();

    let mut violations = Vec::new();
    for file in targets {
        let contents = fs::read_to_string(&file).expect("read DOM overlay source file");
        let rel = file
            .strip_prefix(manifest_dir)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        let is_pointer_stream_scope = rel
            .starts_with("crates/monoxus-dom-foundation/src/foundation/overlay/")
            || file.file_name().and_then(|n| n.to_str()) == Some("runtime.rs");
        let allow_pointer_stream = pointer_stream_runtime_allowlist.contains(&rel.as_str());

        for (idx, line) in contents.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            for pat in forbidden_defs {
                if line.contains(pat) {
                    violations.push(format!(
                        "{rel}:{}: duplicate core overlay orchestration `{pat}`",
                        idx + 1
                    ));
                }
            }
            for pat in forbidden_raw_timers {
                if line.contains(pat) {
                    violations.push(format!(
                        "{rel}:{}: raw timer `{pat}` forbidden outside foundation/{{host,browser}}/ (use ClockHost / CancellableDelay)",
                        idx + 1
                    ));
                }
            }
            if is_pointer_stream_scope
                && !allow_pointer_stream
                && line.contains("start_document_pointer_stream")
            {
                violations.push(format!(
                    "{rel}:{}: direct `start_document_pointer_stream` call outside foundation/host.rs (use GraceCorridorHandle / OverlayPointerHost)",
                    idx + 1
                ));
            }
        }
    }

    for rel in required_core_delegation_files {
        let path = manifest_dir.join(rel);
        let contents = fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("read required core delegation file {rel}: {err}"));
        if !contents.contains("monoxus_core::") {
            violations.push(format!(
                "{rel}: promoted DOM file must import/delegate to `monoxus_core::`"
            ));
        }
    }

    assert!(
        violations.is_empty(),
        "DOM overlay crates must delegate orchestration to monoxus-core SSoT:\n{}",
        violations.join("\n")
    );
}
