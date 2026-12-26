mod calendars;
mod checks_toggles;
mod command_palette;
mod date_pickers;
mod datetime_fields;
mod dialogs_drawers;
mod disclosure_action;
mod display_status;
mod floating_feedback;
mod forms_field_label;
mod inputs_layout;
mod menus_navigation;
mod navigation_layout;
mod slider_otp;

use std::collections::{BTreeMap, BTreeSet};

use monoxus_site::api_schema::{find_component_doc, part_display_name};
use storybooxus::StoryContext;

use crate::story;

// ---------------------------------------------------------------------------
// 2. Exhaustive 4-Bucket `api_schema` Part & Prop Coverage Guard
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum ExclusionReason {
    InteractiveState,
    EventCallback,
    FormPlumbing,
    DomOrPortalPlumbing,
    BoundaryCollisionTuning,
    PartLevelOverride,
    ScreenReaderOnly,
    GlobalPresentation,
    CompatAlias,
}

struct ComponentCoverageSpec<'a> {
    slug: &'a str,
    story_source: &'a str,
    story_parts: &'a [&'a str],
    excluded_parts: &'a [(&'a str, ExclusionReason)],
    /// `(part_name, prop_name, story_slug, control_key)`
    control_props: &'a [(&'a str, &'a str, &'a str, &'a str)],
    /// `(part_name, prop_name)` demonstrated structurally in story source/RSX.
    story_props: &'a [(&'a str, &'a str)],
    /// `(part_name, prop_name, story_slug)` wired to runtime state inspector.
    wired_runtime_callbacks: &'a [(&'a str, &'a str, &'a str)],
    /// `(part_name, prop_name, ExclusionReason)`
    excluded_props: &'a [(&'a str, &'a str, ExclusionReason)],
}

fn verify_component_coverage(spec: &ComponentCoverageSpec<'_>) {
    let doc = find_component_doc(spec.slug)
        .unwrap_or_else(|| panic!("api_schema missing component {}", spec.slug));

    let mut actual_parts: BTreeMap<&str, &monoxus_site::api_schema::PartDoc> = BTreeMap::new();
    for part in doc.parts {
        actual_parts.insert(part.name, part);
    }

    let mut mapped_parts: BTreeSet<&str> = BTreeSet::new();
    let mut excluded_part_set: BTreeSet<&str> = BTreeSet::new();

    for &part_name in spec.story_parts {
        let part = actual_parts
            .get(part_name)
            .unwrap_or_else(|| panic!("{}: stale story_part {part_name}", spec.slug));
        assert!(
            mapped_parts.insert(part_name),
            "{}: duplicate story_part {part_name}",
            spec.slug
        );
        let display = part_display_name(doc, part);
        assert!(
            spec.story_source.contains(&display),
            "{}: story_part {part_name} (public token `{display}`) not found in story source",
            spec.slug
        );
    }

    for &(part_name, _reason) in spec.excluded_parts {
        assert!(
            actual_parts.contains_key(part_name),
            "{}: stale excluded_part {part_name}",
            spec.slug
        );
        assert!(
            mapped_parts.insert(part_name),
            "{}: duplicate part mapping for {part_name}",
            spec.slug
        );
        excluded_part_set.insert(part_name);
    }

    for part in doc.parts {
        assert!(
            mapped_parts.contains(part.name),
            "{}: unmapped api_schema part {}",
            spec.slug,
            part.name
        );
    }

    // Collect every actual (part, prop) pair across non-excluded parts.
    let mut actual_props: BTreeSet<(&str, &str)> = BTreeSet::new();
    for part in doc.parts {
        if excluded_part_set.contains(part.name) {
            continue;
        }
        for prop in part.props {
            actual_props.insert((part.name, prop.name));
        }
    }

    let mut mapped_props: BTreeSet<(&str, &str)> = BTreeSet::new();

    for &(part_name, prop_name, story_slug, control_key) in spec.control_props {
        assert!(
            actual_props.contains(&(part_name, prop_name)),
            "{}: stale control_prop ({part_name}, {prop_name})",
            spec.slug
        );
        assert!(
            mapped_props.insert((part_name, prop_name)),
            "{}: duplicate prop mapping ({part_name}, {prop_name})",
            spec.slug
        );
        let s = story(story_slug);
        assert!(
            s.control_specs().iter().any(|c| c.key == control_key),
            "{}: story `{story_slug}` missing control key `{control_key}` for ({part_name}, {prop_name})",
            spec.slug
        );
    }

    for &(part_name, prop_name) in spec.story_props {
        assert!(
            actual_props.contains(&(part_name, prop_name)),
            "{}: stale story_prop ({part_name}, {prop_name})",
            spec.slug
        );
        assert!(
            mapped_props.insert((part_name, prop_name)),
            "{}: duplicate prop mapping ({part_name}, {prop_name})",
            spec.slug
        );
        assert!(
            spec.story_source.contains(prop_name),
            "{}: story_prop ({part_name}, {prop_name}) not evidenced in story source",
            spec.slug
        );
    }

    for &(part_name, prop_name, story_slug) in spec.wired_runtime_callbacks {
        assert!(
            actual_props.contains(&(part_name, prop_name)),
            "{}: stale wired_runtime callback ({part_name}, {prop_name})",
            spec.slug
        );
        assert!(
            mapped_props.insert((part_name, prop_name)),
            "{}: duplicate prop mapping ({part_name}, {prop_name})",
            spec.slug
        );
        assert!(
            spec.story_source.contains(prop_name),
            "{}: wired_runtime ({part_name}, {prop_name}) not evidenced in story source",
            spec.slug
        );
        let ctx = StoryContext::headless(story(story_slug).instantiate());
        assert!(
            !ctx.inspect_state().is_empty(),
            "{}: wired_runtime story `{story_slug}` has empty inspect_state()",
            spec.slug
        );
    }

    for &(part_name, prop_name, _reason) in spec.excluded_props {
        assert!(
            actual_props.contains(&(part_name, prop_name)),
            "{}: stale excluded_prop ({part_name}, {prop_name})",
            spec.slug
        );
        assert!(
            mapped_props.insert((part_name, prop_name)),
            "{}: duplicate prop mapping ({part_name}, {prop_name})",
            spec.slug
        );
    }

    let unmapped: Vec<(&str, &str)> = actual_props.difference(&mapped_props).copied().collect();
    assert!(
        unmapped.is_empty(),
        "{}: unmapped api_schema props: {unmapped:?}",
        spec.slug
    );
}

#[test]
fn exhaustive_api_schema_part_and_prop_coverage_for_registered_components() {
    checks_toggles::verify();
    disclosure_action::verify();
    dialogs_drawers::verify();
    floating_feedback::verify();
    forms_field_label::verify();
    menus_navigation::verify();
    inputs_layout::verify();
    display_status::verify();
    slider_otp::verify();
    command_palette::verify();
    navigation_layout::verify();
    calendars::verify();
    datetime_fields::verify();
    date_pickers::verify();
}
