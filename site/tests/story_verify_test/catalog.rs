use monoxus_site::stories::{
    all_stories, find_story, shared::STORY_CATEGORY, stories_for_component,
};
use storybooxus::storycore::{ControlBinding, ViewportPreset};
use storybooxus::verify::{VerifyConfig, run_story_suite};

use crate::story;

const SLUGS: [&str; 139] = [
    "accessible-icon",
    "accordion",
    "accordion-multiple",
    "accordion-hidden-until-found",
    "alert-dialog",
    "alert-dialog-detached-triggers",
    "alert-dialog-controlled-multiple-triggers",
    "alert-dialog-open-from-menu",
    "aspect-ratio",
    "aspect-ratio-square",
    "avatar",
    "button",
    "button-link",
    "button-icon",
    "button-async",
    "calendar",
    "calendar-selects",
    "calendar-presets",
    "calendar-max-days",
    "carousel",
    "carousel-vertical",
    "carousel-autoplay",
    "checkbox",
    "checkbox-group",
    "checkbox-parent",
    "checkbox-nested-parent",
    "collapsible",
    "combobox",
    "combobox-create-items",
    "combobox-multiple",
    "combobox-grouped",
    "combobox-async-single",
    "combobox-async-multiple",
    "combobox-virtualized",
    "command",
    "command-dialog",
    "context-menu",
    "context-menu-submenu",
    "date-field",
    "date-field-validation",
    "date-picker",
    "date-range-field",
    "date-range-picker",
    "dialog",
    "dialog-nested",
    "dialog-focus-management",
    "dialog-outside-scroll",
    "dialog-inside-scroll",
    "dialog-uncontained",
    "dialog-detached-triggers",
    "dialog-controlled-multiple-triggers",
    "dialog-open-from-menu",
    "drawer",
    "drawer-detached",
    "drawer-indent",
    "drawer-nested",
    "drawer-non-modal",
    "drawer-snap-points",
    "drawer-swipe-area",
    "drawer-virtual-keyboard",
    "field",
    "field-fieldset",
    "label",
    "menu",
    "menu-open-on-hover",
    "menu-checkbox-items",
    "menu-radio-items",
    "menu-group-labels",
    "menu-nested",
    "menu-detached-triggers",
    "menu-controlled-multiple-triggers",
    "menu-arrow",
    "menu-animating",
    "menubar",
    "meter",
    "navigation-menu",
    "navigation-menu-nested",
    "navigation-menu-nested-inline",
    "otp-field",
    "otp-field-alphanumeric",
    "otp-field-grouped",
    "otp-field-custom-sanitize",
    "otp-field-password",
    "pagination",
    "pagination-siblings",
    "popover",
    "popover-open-on-hover",
    "popover-detached-triggers",
    "popover-controlled-multiple-triggers",
    "popover-animating",
    "preview-card",
    "preview-card-detached-triggers",
    "preview-card-controlled-multiple-triggers",
    "preview-card-animating",
    "progress",
    "radio-group",
    "range-calendar",
    "range-calendar-min-max",
    "range-calendar-exclude-disabled",
    "rating-group",
    "rating-group-half-stars",
    "resizable",
    "scroll-area",
    "scroll-area-both",
    "scroll-area-scroll-fade",
    "select",
    "select-grouped",
    "select-multiple",
    "select-object-values",
    "separator",
    "slider",
    "slider-range-slider",
    "slider-steps",
    "slider-marks",
    "slider-edge-alignment",
    "slider-vertical",
    "switch",
    "tabs",
    "tabs-animated-panels",
    "time-field",
    "time-field-validation",
    "time-range-field",
    "toast",
    "toast-anchored",
    "toast-custom-position",
    "toast-undo",
    "toast-promise",
    "toast-custom",
    "toast-deduplicate",
    "toast-varying-heights",
    "toggle",
    "toggle-group",
    "toggle-group-multiple",
    "toolbar",
    "tooltip",
    "tooltip-detached-triggers",
    "tooltip-controlled-multiple-triggers",
    "tooltip-animating",
    "visually-hidden",
];

const ALLOWED_CONTROL_CATEGORIES: [&str; 5] = [
    "Content",
    "State",
    "Behavior",
    "Positioning",
    "Dismissal",
];

// ---------------------------------------------------------------------------
// 1. Catalog, Lexicographical & Convention Guard
// ---------------------------------------------------------------------------

#[test]
fn catalog_ordering_conventions_and_storybooxus_verify_suite() {
    let stories = all_stories();
    let slugs: Vec<&str> = stories.iter().map(|s| s.slug()).collect();
    assert_eq!(slugs, SLUGS.to_vec());

    // Enforce contiguous lexicographical component_name blocks with Default first.
    let mut seen_components: Vec<&str> = Vec::new();
    for s in &stories {
        assert_eq!(s.meta().category, STORY_CATEGORY, "{}", s.slug());
        assert_eq!(
            s.default_presentation().viewport,
            ViewportPreset::Responsive,
            "{}",
            s.slug()
        );
        assert!(find_story(s.slug()).is_some(), "{}", s.slug());
        assert!(s.presets().is_empty(), "{} has presets", s.slug());
        assert!(s.fixtures().is_empty(), "{} has fixtures", s.slug());

        for spec in s.control_specs() {
            let cat = spec.category.as_deref().unwrap_or("");
            assert!(
                ALLOWED_CONTROL_CATEGORIES.contains(&cat),
                "story {} control {} has invalid category {:?}",
                s.slug(),
                spec.key,
                spec.category
            );
        }

        let comp = s.meta().component_name;
        let comp_slug = comp.to_ascii_lowercase().replace(' ', "-");
        if seen_components.last().copied() != Some(comp) {
            if let Some(&prev) = seen_components.last() {
                assert!(
                    prev < comp,
                    "components must be strictly lexicographical: {prev} !< {comp}"
                );
            }
            assert!(
                !seen_components.contains(&comp),
                "component {comp} appears in non-contiguous blocks"
            );
            seen_components.push(comp);
            assert_eq!(
                s.meta().title,
                "Default",
                "first story for {comp} must be Default"
            );
            assert_eq!(
                s.slug(),
                comp_slug,
                "Default story slug for {comp} must equal {comp_slug}"
            );
        } else {
            let prefix = format!("{comp_slug}-");
            assert!(
                s.slug().starts_with(&prefix),
                "variant story {} must start with {prefix}",
                s.slug()
            );
            assert_ne!(
                s.meta().title,
                "Default",
                "only first story for {comp} may be titled Default"
            );
        }
    }
    assert_eq!(
        seen_components,
        vec![
            "Accessible Icon",
            "Accordion",
            "Alert Dialog",
            "Aspect Ratio",
            "Avatar",
            "Button",
            "Calendar",
            "Carousel",
            "Checkbox",
            "Collapsible",
            "Combobox",
            "Command",
            "Context Menu",
            "Date Field",
            "Date Picker",
            "Date Range Field",
            "Date Range Picker",
            "Dialog",
            "Drawer",
            "Field",
            "Label",
            "Menu",
            "Menubar",
            "Meter",
            "Navigation Menu",
            "OTP Field",
            "Pagination",
            "Popover",
            "Preview Card",
            "Progress",
            "Radio Group",
            "Range Calendar",
            "Rating Group",
            "Resizable",
            "Scroll Area",
            "Select",
            "Separator",
            "Slider",
            "Switch",
            "Tabs",
            "Time Field",
            "Time Range Field",
            "Toast",
            "Toggle",
            "Toggle Group",
            "Toolbar",
            "Tooltip",
            "Visually Hidden"
        ]
    );
    assert!(find_story("unknown-story").is_none());

    assert_eq!(
        story("accordion").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("alert-dialog").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("avatar").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("meter").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("otp-field").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("progress").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("button").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("checkbox").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("collapsible").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("dialog").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("drawer").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("field").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("label").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("radio-group").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("switch").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("tooltip").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("visually-hidden").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("date-field").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("time-field").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("date-range-field").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("time-range-field").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("date-picker").control_specs()[0].binding,
        ControlBinding::Children
    );
    assert_eq!(
        story("date-range-picker").control_specs()[0].binding,
        ControlBinding::Children
    );

    // Tailwind-styled DOM stories are not GPU-safe by design (utility classes + monoxus-owned CSS vars).
    let report = run_story_suite(
        &stories,
        &VerifyConfig {
            audit_gpu_safe_html: false,
            ..VerifyConfig::default()
        },
    );
    assert!(
        report.is_ok(),
        "story verification suite failed:\n{}",
        report.to_summary_string()
    );
    assert_eq!(report.outcomes.len(), 139);
    assert_eq!(stories_for_component("Accessible Icon").len(), 1);
    assert_eq!(
        stories_for_component("Accessible Icon")[0].slug(),
        "accessible-icon"
    );
    assert_eq!(stories_for_component("Accordion").len(), 3);
    assert_eq!(stories_for_component("Accordion")[0].slug(), "accordion");
    assert_eq!(stories_for_component("Alert Dialog").len(), 4);
    assert_eq!(stories_for_component("Alert Dialog")[0].slug(), "alert-dialog");
    assert_eq!(stories_for_component("Aspect Ratio").len(), 2);
    assert_eq!(
        stories_for_component("Aspect Ratio")[0].slug(),
        "aspect-ratio"
    );
    assert_eq!(stories_for_component("Avatar").len(), 1);
    assert_eq!(stories_for_component("Avatar")[0].slug(), "avatar");
    assert_eq!(stories_for_component("Calendar").len(), 4);
    assert_eq!(stories_for_component("Calendar")[0].slug(), "calendar");
    assert_eq!(stories_for_component("Carousel").len(), 3);
    assert_eq!(stories_for_component("Carousel")[0].slug(), "carousel");
    assert_eq!(stories_for_component("Checkbox").len(), 4);
    assert_eq!(stories_for_component("Checkbox")[0].slug(), "checkbox");
    assert_eq!(stories_for_component("Collapsible").len(), 1);
    assert_eq!(stories_for_component("Collapsible")[0].slug(), "collapsible");
    assert_eq!(stories_for_component("Combobox").len(), 7);
    assert_eq!(stories_for_component("Combobox")[0].slug(), "combobox");
    assert_eq!(stories_for_component("Command").len(), 2);
    assert_eq!(stories_for_component("Command")[0].slug(), "command");
    assert_eq!(stories_for_component("Context Menu").len(), 2);
    assert_eq!(stories_for_component("Context Menu")[0].slug(), "context-menu");
    assert_eq!(stories_for_component("Date Field").len(), 2);
    assert_eq!(stories_for_component("Date Field")[0].slug(), "date-field");
    assert_eq!(stories_for_component("Date Picker").len(), 1);
    assert_eq!(stories_for_component("Date Picker")[0].slug(), "date-picker");
    assert_eq!(stories_for_component("Date Range Field").len(), 1);
    assert_eq!(
        stories_for_component("Date Range Field")[0].slug(),
        "date-range-field"
    );
    assert_eq!(stories_for_component("Date Range Picker").len(), 1);
    assert_eq!(
        stories_for_component("Date Range Picker")[0].slug(),
        "date-range-picker"
    );
    assert_eq!(stories_for_component("Dialog").len(), 9);
    assert_eq!(stories_for_component("Dialog")[0].slug(), "dialog");
    assert_eq!(stories_for_component("Drawer").len(), 8);
    assert_eq!(stories_for_component("Drawer")[0].slug(), "drawer");
    assert_eq!(stories_for_component("Field").len(), 2);
    assert_eq!(stories_for_component("Field")[0].slug(), "field");
    assert_eq!(stories_for_component("Label").len(), 1);
    assert_eq!(stories_for_component("Label")[0].slug(), "label");
    assert_eq!(stories_for_component("Menu").len(), 10);
    assert_eq!(stories_for_component("Menu")[0].slug(), "menu");
    assert_eq!(stories_for_component("Menubar").len(), 1);
    assert_eq!(stories_for_component("Menubar")[0].slug(), "menubar");
    assert_eq!(stories_for_component("Meter").len(), 1);
    assert_eq!(stories_for_component("Meter")[0].slug(), "meter");
    assert_eq!(stories_for_component("Navigation Menu").len(), 3);
    assert_eq!(
        stories_for_component("Navigation Menu")[0].slug(),
        "navigation-menu"
    );
    assert_eq!(stories_for_component("OTP Field").len(), 5);
    assert_eq!(stories_for_component("OTP Field")[0].slug(), "otp-field");
    assert_eq!(stories_for_component("Pagination").len(), 2);
    assert_eq!(stories_for_component("Pagination")[0].slug(), "pagination");
    assert_eq!(stories_for_component("Popover").len(), 5);
    assert_eq!(stories_for_component("Popover")[0].slug(), "popover");
    assert_eq!(stories_for_component("Preview Card").len(), 4);
    assert_eq!(stories_for_component("Preview Card")[0].slug(), "preview-card");
    assert_eq!(stories_for_component("Progress").len(), 1);
    assert_eq!(stories_for_component("Progress")[0].slug(), "progress");
    assert_eq!(stories_for_component("Radio Group").len(), 1);
    assert_eq!(stories_for_component("Radio Group")[0].slug(), "radio-group");
    assert_eq!(stories_for_component("Range Calendar").len(), 3);
    assert_eq!(
        stories_for_component("Range Calendar")[0].slug(),
        "range-calendar"
    );
    assert_eq!(stories_for_component("Rating Group").len(), 2);
    assert_eq!(
        stories_for_component("Rating Group")[0].slug(),
        "rating-group"
    );
    assert_eq!(stories_for_component("Resizable").len(), 1);
    assert_eq!(stories_for_component("Resizable")[0].slug(), "resizable");
    assert_eq!(stories_for_component("Scroll Area").len(), 3);
    assert_eq!(stories_for_component("Scroll Area")[0].slug(), "scroll-area");
    assert_eq!(stories_for_component("Separator").len(), 1);
    assert_eq!(stories_for_component("Separator")[0].slug(), "separator");
    assert_eq!(stories_for_component("Slider").len(), 6);
    assert_eq!(stories_for_component("Slider")[0].slug(), "slider");
    assert_eq!(stories_for_component("Switch").len(), 1);
    assert_eq!(stories_for_component("Switch")[0].slug(), "switch");
    assert_eq!(stories_for_component("Tabs").len(), 2);
    assert_eq!(stories_for_component("Tabs")[0].slug(), "tabs");
    assert_eq!(stories_for_component("Time Field").len(), 2);
    assert_eq!(stories_for_component("Time Field")[0].slug(), "time-field");
    assert_eq!(stories_for_component("Time Range Field").len(), 1);
    assert_eq!(
        stories_for_component("Time Range Field")[0].slug(),
        "time-range-field"
    );
    assert_eq!(stories_for_component("Toast").len(), 8);
    assert_eq!(stories_for_component("Toast")[0].slug(), "toast");
    assert_eq!(stories_for_component("Toggle").len(), 1);
    assert_eq!(stories_for_component("Toggle")[0].slug(), "toggle");
    assert_eq!(stories_for_component("Toggle Group").len(), 2);
    assert_eq!(stories_for_component("Toggle Group")[0].slug(), "toggle-group");
    assert_eq!(stories_for_component("Toolbar").len(), 1);
    assert_eq!(stories_for_component("Toolbar")[0].slug(), "toolbar");
    assert_eq!(stories_for_component("Tooltip").len(), 4);
    assert_eq!(stories_for_component("Tooltip")[0].slug(), "tooltip");
    assert_eq!(stories_for_component("Visually Hidden").len(), 1);
    assert_eq!(
        stories_for_component("Visually Hidden")[0].slug(),
        "visually-hidden"
    );
}
