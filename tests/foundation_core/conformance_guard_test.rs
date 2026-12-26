//! Monotonic ratcheting conformance coverage guard for `ui/monoxus`.
//!
//! Enforces that every registered Wave-1 component implements its canonical
//! archetype conformance suite with zero unexempted gaps, zero stale exemptions,
//! zero `#[ignore]` attributes, and `<= 650` LoC per file, while also verifying
//! `tests/common/**/*.rs` 1:1 module inclusion and `<= 650` LoC hygiene.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::common::conformance::{
    A2_MODAL_SHIELD_FOCUS_RETURN, A2_PLACEMENT_FLIP_SHIFT, Archetype, ComponentConformanceEntry,
    InvariantExemption,
};

const MAX_CONFORMANCE_FILE_LOC: usize = 650;

const CONFORMANCE_COMPONENTS: &[ComponentConformanceEntry] = &[
    // Archetype 1: ScrollableList (6 components, 0 exemptions)
    ComponentConformanceEntry { domain: "menus_select", component: "select", archetype: Archetype::ScrollableList },
    ComponentConformanceEntry { domain: "menus_select", component: "combobox", archetype: Archetype::ScrollableList },
    ComponentConformanceEntry { domain: "menus_select", component: "menu", archetype: Archetype::ScrollableList },
    ComponentConformanceEntry { domain: "menus_select", component: "context_menu", archetype: Archetype::ScrollableList },
    ComponentConformanceEntry { domain: "menus_select", component: "menubar", archetype: Archetype::ScrollableList },
    ComponentConformanceEntry { domain: "menus_select", component: "command", archetype: Archetype::ScrollableList },
    // Archetype 2: Overlay (6 components, 5 capability exemptions)
    ComponentConformanceEntry { domain: "overlays", component: "dialog", archetype: Archetype::Overlay },
    ComponentConformanceEntry { domain: "overlays", component: "alert_dialog", archetype: Archetype::Overlay },
    ComponentConformanceEntry { domain: "overlays", component: "drawer", archetype: Archetype::Overlay },
    ComponentConformanceEntry { domain: "overlays", component: "popover", archetype: Archetype::Overlay },
    ComponentConformanceEntry { domain: "overlays", component: "tooltip", archetype: Archetype::Overlay },
    ComponentConformanceEntry { domain: "overlays", component: "preview_card", archetype: Archetype::Overlay },
];

const CONFORMANCE_EXEMPTIONS: &[InvariantExemption] = &[
    InvariantExemption {
        component: "dialog",
        invariant: A2_PLACEMENT_FLIP_SHIFT,
        reason: "viewport modal dialog has no trigger-relative floating positioner",
    },
    InvariantExemption {
        component: "alert_dialog",
        invariant: A2_PLACEMENT_FLIP_SHIFT,
        reason: "viewport modal alertdialog has no trigger-relative floating positioner",
    },
    InvariantExemption {
        component: "drawer",
        invariant: A2_PLACEMENT_FLIP_SHIFT,
        reason: "edge-docked sheet has no trigger-relative floating positioner",
    },
    InvariantExemption {
        component: "tooltip",
        invariant: A2_MODAL_SHIELD_FOCUS_RETURN,
        reason: "non-modal hover/focus hint never traps focus or shields siblings per WAI-ARIA/Base UI contract",
    },
    InvariantExemption {
        component: "preview_card",
        invariant: A2_MODAL_SHIELD_FOCUS_RETURN,
        reason: "non-modal hover preview card never traps focus or shields siblings per Base UI contract",
    },
];

fn strip_line_comments(source: &str) -> String {
    source
        .lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn has_ignore_attribute(code_no_comments: &str) -> bool {
    let compact: String = code_no_comments
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    compact.contains("#[ignore]") || compact.contains("#[ignore=") || compact.contains("#[ignore(")
}

/// Extracts the macro invocation body `(...)` for `macro_name` (e.g. `declare_overlay_conformance_tests!`).
fn extract_macro_invocation_args(code_no_comments: &str, macro_name: &str) -> Option<String> {
    let start = code_no_comments.find(macro_name)? + macro_name.len();
    let rest = code_no_comments[start..].trim_start();
    let open = rest.chars().next()?;
    let close = match open {
        '(' => ')',
        '{' => '}',
        '[' => ']',
        _ => return None,
    };
    let mut depth = 0usize;
    let mut body_start = None;
    for (idx, ch) in rest.char_indices() {
        if ch == open {
            if depth == 0 {
                body_start = Some(idx + ch.len_utf8());
            }
            depth += 1;
        } else if ch == close {
            depth -= 1;
            if depth == 0 {
                return Some(rest[body_start?..idx].to_string());
            }
        }
    }
    None
}

/// Parses `exempt: [ID1, ID2]` from macro arguments into a sorted set of invariant IDs.
fn parse_exempt_invariants(macro_args: &str) -> Result<BTreeSet<String>, String> {
    let Some(ex_pos) = macro_args.find("exempt:") else {
        return Ok(BTreeSet::new());
    };
    let rest = macro_args[ex_pos + "exempt:".len()..].trim_start();
    let Some(inner) = rest.strip_prefix('[') else {
        return Err("malformed `exempt:` clause: expected `[...]`".to_string());
    };
    let Some(end) = inner.find(']') else {
        return Err("malformed `exempt:` clause: missing closing `]`".to_string());
    };
    let mut out = BTreeSet::new();
    for tok in inner[..end].split(',') {
        let id = tok.trim();
        if !id.is_empty() {
            out.insert(id.to_string());
        }
    }
    Ok(out)
}

/// Pure validator helper checked by both the live repo guard and synthetic negative unit tests.
fn validate_conformance_source(
    entry: &ComponentConformanceEntry,
    source: &str,
    exemptions: &[InvariantExemption],
) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let label = format!("tests/{}/{}/conformance_test.rs", entry.domain, entry.component);
    let loc = source.lines().count();
    if loc > MAX_CONFORMANCE_FILE_LOC {
        errors.push(format!("{label}: {loc} LoC exceeds {MAX_CONFORMANCE_FILE_LOC}-LoC cap"));
    }

    let code = strip_line_comments(source);
    if has_ignore_attribute(&code) {
        errors.push(format!("{label}: #[ignore] attributes are forbidden in conformance tests"));
    }

    let macro_name = entry.archetype.macro_name();
    let Some(args) = extract_macro_invocation_args(&code, macro_name) else {
        errors.push(format!("{label}: missing required macro invocation `{macro_name}(...)`"));
        return Err(errors);
    };

    let opted_out = match parse_exempt_invariants(&args) {
        Ok(set) => set,
        Err(msg) => {
            errors.push(format!("{label}: {msg}"));
            return Err(errors);
        }
    };

    let canonical: BTreeSet<&str> = entry.archetype.invariants().iter().copied().collect();
    let registered_exempt: BTreeSet<&str> = exemptions
        .iter()
        .filter(|ex| ex.component == entry.component)
        .map(|ex| ex.invariant)
        .collect();

    for inv in &opted_out {
        if !canonical.contains(inv.as_str()) {
            errors.push(format!("{label}: unknown invariant `{inv}` in exempt list"));
        } else if !registered_exempt.contains(inv.as_str()) {
            errors.push(format!(
                "{label}: unexempted opt-out `{inv}` is missing from CONFORMANCE_EXEMPTIONS"
            ));
        }
    }

    for &reg in &registered_exempt {
        if !opted_out.contains(reg) {
            errors.push(format!(
                "{label}: stale exemption `{reg}` is registered in CONFORMANCE_EXEMPTIONS but no longer opted out"
            ));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn parse_mod_declarations(content: &str) -> BTreeSet<String> {
    let mut mods = BTreeSet::new();
    for line in content.lines() {
        let trimmed = line.trim();
        let rest = trimmed
            .strip_prefix("pub(crate) mod ")
            .or_else(|| trimmed.strip_prefix("pub(super) mod "))
            .or_else(|| trimmed.strip_prefix("pub mod "))
            .or_else(|| trimmed.strip_prefix("mod "));
        let Some(rest) = rest else { continue };
        let Some(name) = rest.strip_suffix(';') else { continue };
        mods.insert(name.to_string());
    }
    mods
}

fn verify_common_dir_recursive(dir: &Path, rel_label: &str, violations: &mut Vec<String>) {
    let mod_path = dir.join("mod.rs");
    let content = match fs::read_to_string(&mod_path) {
        Ok(c) => c,
        Err(err) => {
            violations.push(format!("read {rel_label}/mod.rs: {err}"));
            return;
        }
    };
    let loc = content.lines().count();
    if loc > MAX_CONFORMANCE_FILE_LOC {
        violations.push(format!(
            "{rel_label}/mod.rs: {loc} LoC exceeds {MAX_CONFORMANCE_FILE_LOC}-LoC cap"
        ));
    }
    let declared = parse_mod_declarations(&content);
    let mut expected = BTreeSet::new();
    let mut subdirs = Vec::new();

    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("read {rel_label}: {e}")) {
        let entry = entry.expect("read dir entry");
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            expected.insert(name.clone());
            subdirs.push((path, format!("{rel_label}/{name}")));
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") && name != "mod.rs" {
            let file_loc = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("read {rel_label}/{name}: {e}"))
                .lines()
                .count();
            if file_loc > MAX_CONFORMANCE_FILE_LOC {
                violations.push(format!(
                    "{rel_label}/{name}: {file_loc} LoC exceeds {MAX_CONFORMANCE_FILE_LOC}-LoC cap"
                ));
            }
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                expected.insert(stem.to_string());
            }
        }
    }

    if declared != expected {
        violations.push(format!(
            "{rel_label}/mod.rs mod declarations ({declared:?}) must match sibling .rs files and child dirs ({expected:?}) 1:1"
        ));
    }

    subdirs.sort();
    for (sub_path, sub_label) in subdirs {
        verify_common_dir_recursive(&sub_path, &sub_label, violations);
    }
}

#[test]
fn conformance_guard_wave1_ratchet_and_common_hygiene() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tests_dir = manifest_dir.join("tests");
    let mut violations = Vec::new();

    let registered_components: BTreeSet<&str> = CONFORMANCE_COMPONENTS
        .iter()
        .map(|e| e.component)
        .collect();
    assert_eq!(
        registered_components.len(),
        CONFORMANCE_COMPONENTS.len(),
        "duplicate component in CONFORMANCE_COMPONENTS"
    );

    for ex in CONFORMANCE_EXEMPTIONS {
        if ex.reason.trim().is_empty() {
            violations.push(format!(
                "exemption ({}, {}) must have a non-empty reason",
                ex.component, ex.invariant
            ));
        }
        if !registered_components.contains(ex.component) {
            violations.push(format!(
                "exemption references unregistered component `{}`",
                ex.component
            ));
        }
    }

    for entry in CONFORMANCE_COMPONENTS {
        let comp_dir = tests_dir.join(entry.domain).join(entry.component);
        let mod_path = comp_dir.join("mod.rs");
        let mod_src = fs::read_to_string(&mod_path).unwrap_or_else(|e| {
            panic!("read tests/{}/{}/mod.rs: {e}", entry.domain, entry.component)
        });
        if !parse_mod_declarations(&mod_src).contains("conformance_test") {
            violations.push(format!(
                "tests/{}/{}/mod.rs must declare `mod conformance_test;`",
                entry.domain, entry.component
            ));
        }

        let conf_path = comp_dir.join("conformance_test.rs");
        let conf_src = match fs::read_to_string(&conf_path) {
            Ok(src) => src,
            Err(err) => {
                violations.push(format!(
                    "missing tests/{}/{}/conformance_test.rs: {err}",
                    entry.domain, entry.component
                ));
                continue;
            }
        };
        if let Err(mut errs) = validate_conformance_source(entry, &conf_src, CONFORMANCE_EXEMPTIONS)
        {
            violations.append(&mut errs);
        }
    }

    verify_common_dir_recursive(&tests_dir.join("common"), "tests/common", &mut violations);

    assert!(
        violations.is_empty(),
        "conformance guard violations:\n{}",
        violations.join("\n")
    );
}

#[test]
fn conformance_guard_rejects_synthetic_violations() {
    let popover = ComponentConformanceEntry {
        domain: "overlays",
        component: "popover",
        archetype: Archetype::Overlay,
    };
    let dialog = ComponentConformanceEntry {
        domain: "overlays",
        component: "dialog",
        archetype: Archetype::Overlay,
    };

    // (a) Unexempted opt-out must be rejected
    let unexempted = validate_conformance_source(
        &popover,
        "declare_overlay_conformance_tests!(popover_spec, exempt: [A2_PLACEMENT_FLIP_SHIFT]);",
        CONFORMANCE_EXEMPTIONS,
    );
    let errs = unexempted.expect_err("validator must reject unexempted opt-out");
    assert!(
        errs.iter().any(|e| e.contains("unexempted opt-out")),
        "expected unexempted opt-out error, got {errs:?}"
    );

    // (b) Stale exemption must be rejected (monotonic ratchet)
    let stale = validate_conformance_source(
        &dialog,
        "declare_overlay_conformance_tests!(dialog_spec);",
        CONFORMANCE_EXEMPTIONS,
    );
    let errs = stale.expect_err("validator must reject stale exemption");
    assert!(
        errs.iter().any(|e| e.contains("stale exemption")),
        "expected stale exemption error, got {errs:?}"
    );

    // (c) #[ignore] attribute must be rejected
    let ignored = validate_conformance_source(
        &popover,
        "#[ignore]\nfn extra() {}\ndeclare_overlay_conformance_tests!(popover_spec);",
        CONFORMANCE_EXEMPTIONS,
    );
    let errs = ignored.expect_err("validator must reject #[ignore]");
    assert!(
        errs.iter().any(|e| e.contains("#[ignore]")),
        "expected #[ignore] error, got {errs:?}"
    );
}
