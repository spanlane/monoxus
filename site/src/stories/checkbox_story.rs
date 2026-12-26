use dioxus::prelude::*;
use iconoxus::lucide::{Check, Minus};
use monoxus::Checkbox;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const LABEL_CLASS: &str = "flex items-center gap-2 text-sm text-foreground select-none";
const CHECKBOX_CLASS: &str = "flex size-4 shrink-0 items-center justify-center rounded-sm border border-border-input bg-background text-background outline-none transition-colors data-[checked]:border-dark data-[checked]:bg-dark data-[indeterminate]:border-dark data-[indeterminate]:bg-dark data-[invalid]:border-destructive data-[disabled]:pointer-events-none data-[disabled]:opacity-50 focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";
const INDICATOR_CLASS: &str = "flex items-center justify-center text-background data-[unchecked]:hidden";
const GROUP_CLASS: &str = "flex flex-col items-start gap-2 text-foreground";
const GROUP_LABEL_CLASS: &str = "text-sm font-medium text-foreground";
const NESTED_LIST_CLASS: &str = "flex flex-col items-start gap-2 pl-6";

#[component]
fn ParentCheckboxIcon() -> Element {
    let checked_state = Checkbox::use_context().checked_state();
    rsx! {
        if checked_state == Checkbox::CheckedState::Indeterminate {
            Minus { class: "size-3" }
        } else {
            Check { class: "size-3" }
        }
    }
}

fn format_checked_state(state: Checkbox::CheckedState) -> String {
    match state {
        Checkbox::CheckedState::Checked => String::from("checked"),
        Checkbox::CheckedState::Unchecked => String::from("unchecked"),
        Checkbox::CheckedState::Indeterminate => String::from("indeterminate"),
    }
}

fn format_values_list(values: &[String]) -> String {
    if values.is_empty() {
        String::from("none")
    } else {
        values.join(", ")
    }
}

/// Returns all 4 `Checkbox` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        checkbox_story(),
        checkbox_group_story(),
        checkbox_parent_story(),
        checkbox_nested_parent_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. checkbox (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CheckboxStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Enable notifications",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub invalid: bool,
    #[story(control(label = "Indeterminate", library_value = false, category = "State"))]
    pub indeterminate: bool,
    #[story(control(label = "Keep Mounted", library_value = false, category = "Behavior"))]
    pub keep_mounted: bool,
    /// Live checked state (State Inspector only).
    pub live_checked: String,
    /// Number of checked-state transitions observed (State Inspector only).
    pub change_count: u32,
}

impl Default for CheckboxStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Enable notifications"),
            disabled: false,
            read_only: false,
            invalid: false,
            indeterminate: false,
            keep_mounted: false,
            live_checked: String::from("checked"),
            change_count: 0,
        }
    }
}

pub fn checkbox_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "checkbox",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Tri-state checkbox control paired with a label and presence-managed indicator.",
            component_name: "Checkbox",
            source_file: "ui/monoxus/site/src/stories/checkbox_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CheckboxStoryState::default(),
        story_rsx! {
            state: |state: &CheckboxStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Check;",
                "use monoxus::Checkbox;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    label {
                        class: LABEL_CLASS,
                        Checkbox {
                            default_checked: Checkbox::CheckedState::Checked,
                            #[story(default = false)]
                            disabled: state.disabled,
                            #[story(default = false)]
                            read_only: state.read_only,
                            #[story(default_if = !state.invalid, code = "true")]
                            invalid: state.invalid.then_some(true),
                            #[story(default = false)]
                            indeterminate: state.indeterminate,
                            class: CHECKBOX_CLASS,
                            #[story(stage)]
                            on_checked_change: move |next: Checkbox::CheckedState| {
                                ctx_change.update_state(|s, log| {
                                    let before = s.live_checked.clone();
                                    let after = format_checked_state(next);
                                    s.live_checked = after.clone();
                                    s.change_count += 1;
                                    log.record_transition(0, "checked_change", before, after, None);
                                });
                            },
                            Checkbox::Indicator {
                                #[story(default = false)]
                                keep_mounted: state.keep_mounted,
                                class: INDICATOR_CLASS,
                                Check { class: "size-3" }
                            }
                        }
                        "{state.label}"
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("checked"), s.live_checked.clone()),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_checked = String::from("checked");
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. checkbox-group (Checkbox group)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CheckboxGroupStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub group_disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub group_read_only: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub group_invalid: bool,
    /// Live selected values (State Inspector only).
    pub live_values: Vec<String>,
    /// Number of group value transitions observed (State Inspector only).
    pub change_count: u32,
}

impl Default for CheckboxGroupStoryState {
    fn default() -> Self {
        Self {
            group_disabled: false,
            group_read_only: false,
            group_invalid: false,
            live_values: vec![String::from("fuji-apple")],
            change_count: 0,
        }
    }
}

pub fn checkbox_group_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "checkbox-group",
            title: "Checkbox group",
            category: STORY_CATEGORY,
            description: "Multi-value Checkbox::Group coordinating shared selection state and accessible group labeling.",
            component_name: "Checkbox",
            source_file: "ui/monoxus/site/src/stories/checkbox_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CheckboxGroupStoryState::default(),
        story_rsx! {
            state: |state: &CheckboxGroupStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Check;",
                "use monoxus::Checkbox;",
            ],
            preamble: {
                const APPLES: [(&str, &str); 3] = [
                    ("fuji-apple", "Fuji"),
                    ("gala-apple", "Gala"),
                    ("granny-smith-apple", "Granny Smith"),
                ];
            },
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Checkbox::Group {
                        #[story(code = "vec![\"fuji-apple\".to_string()]")]
                        default_values: vec![String::from("fuji-apple")],
                        #[story(default = false)]
                        disabled: state.group_disabled,
                        #[story(default = false)]
                        read_only: state.group_read_only,
                        #[story(default_if = !state.group_invalid, code = "true")]
                        invalid: state.group_invalid.then_some(true),
                        class: GROUP_CLASS,
                        #[story(stage)]
                        on_values_change: move |next: Vec<String>| {
                            ctx_change.update_state(|s, log| {
                                let before = format_values_list(&s.live_values);
                                let after = format_values_list(&next);
                                s.live_values = next;
                                s.change_count += 1;
                                log.record_transition(0, "values_change", before, after, None);
                            });
                        },
                        Checkbox::GroupLabel {
                            class: GROUP_LABEL_CLASS,
                            "Apples"
                        }
                        for (val, text) in APPLES {
                            label {
                                key: "{val}",
                                class: LABEL_CLASS,
                                Checkbox {
                                    value: val,
                                    class: CHECKBOX_CLASS,
                                    Checkbox::Indicator {
                                        class: INDICATOR_CLASS,
                                        Check { class: "size-3" }
                                    }
                                }
                                "{text}"
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("values"), format_values_list(&s.live_values)),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_values = vec![String::from("fuji-apple")];
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 3. checkbox-parent (Parent checkbox)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct CheckboxParentStoryState {
    /// Live selected values (State Inspector only).
    pub live_values: Vec<String>,
    /// Derived parent tri-state label (State Inspector only).
    pub parent_state: String,
}

impl CheckboxParentStoryState {
    fn initial() -> Self {
        Self {
            live_values: Vec::new(),
            parent_state: String::from("unchecked"),
        }
    }
}

pub fn checkbox_parent_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "checkbox-parent",
            title: "Parent checkbox",
            category: STORY_CATEGORY,
            description: "Parent checkbox coordinating tri-state selection across child checkboxes via all_values.",
            component_name: "Checkbox",
            source_file: "ui/monoxus/site/src/stories/checkbox_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CheckboxParentStoryState::initial(),
        story_rsx! {
            state: |_state: &CheckboxParentStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, Minus};",
                "use monoxus::Checkbox;",
            ],
            preamble: {
                const APPLES: [(&str, &str); 3] = [
                    ("fuji-apple", "Fuji"),
                    ("gala-apple", "Gala"),
                    ("granny-smith-apple", "Granny Smith"),
                ];
                let mut selected = use_signal(Vec::<String>::new);
                let all_apples: Vec<String> =
                    APPLES.iter().map(|(val, _)| (*val).to_string()).collect();
            },
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Checkbox::Group {
                        values: selected(),
                        all_values: all_apples,
                        #[story(code = "move |next| selected.set(next)")]
                        on_values_change: move |next: Vec<String>| {
                            selected.set(next.clone());
                            let next_parent = if next.is_empty() {
                                "unchecked"
                            } else if next.len() == APPLES.len() {
                                "checked"
                            } else {
                                "indeterminate"
                            };
                            ctx_change.update_state(|s, log| {
                                let before = format_values_list(&s.live_values);
                                let after = format_values_list(&next);
                                s.live_values = next;
                                s.parent_state = String::from(next_parent);
                                log.record_transition(0, "values_change", before, after, None);
                            });
                        },
                        class: GROUP_CLASS,
                        label {
                            class: LABEL_CLASS,
                            Checkbox {
                                parent: true,
                                class: CHECKBOX_CLASS,
                                Checkbox::Indicator {
                                    class: INDICATOR_CLASS,
                                    ParentCheckboxIcon {}
                                }
                            }
                            "Apples"
                        }
                        div {
                            class: NESTED_LIST_CLASS,
                            for (val, text) in APPLES {
                                label {
                                    key: "{val}",
                                    class: LABEL_CLASS,
                                    Checkbox {
                                        value: val,
                                        class: CHECKBOX_CLASS,
                                        Checkbox::Indicator {
                                            class: INDICATOR_CLASS,
                                            Check { class: "size-3" }
                                        }
                                    }
                                    "{text}"
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("values"), format_values_list(&s.live_values)),
            (String::from("parent"), s.parent_state.clone()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_values.clear();
        s.parent_state = String::from("unchecked");
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 4. checkbox-nested-parent (Nested parent checkbox)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct CheckboxNestedParentStoryState {
    /// Live top-level permission values (State Inspector only).
    pub main_values: Vec<String>,
    /// Live nested user-management permission values (State Inspector only).
    pub management_values: Vec<String>,
}

pub fn checkbox_nested_parent_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "checkbox-nested-parent",
            title: "Nested parent checkbox",
            category: STORY_CATEGORY,
            description: "Hierarchical nested Checkbox::Group tree with synchronized parent tri-state indicators.",
            component_name: "Checkbox",
            source_file: "ui/monoxus/site/src/stories/checkbox_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CheckboxNestedParentStoryState::default(),
        story_rsx! {
            state: |_state: &CheckboxNestedParentStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, Minus};",
                "use monoxus::Checkbox;",
            ],
            preamble: {
                const MAIN_PERMISSIONS: [&str; 3] = [
                    "view-dashboard",
                    "manage-users",
                    "access-reports",
                ];
                const USER_MANAGEMENT_PERMISSIONS: [(&str, &str); 4] = [
                    ("create-user", "Create User"),
                    ("edit-user", "Edit User"),
                    ("delete-user", "Delete User"),
                    ("assign-roles", "Assign Roles"),
                ];
                let mut main_values = use_signal(Vec::<String>::new);
                let mut management_values = use_signal(Vec::<String>::new);
                let all_main: Vec<String> =
                    MAIN_PERMISSIONS.iter().map(|val| (*val).to_string()).collect();
                let all_management: Vec<String> = USER_MANAGEMENT_PERMISSIONS
                    .iter()
                    .map(|(val, _)| (*val).to_string())
                    .collect();
            },
            stage_setup: {
                let ctx_main = ctx.clone();
                let ctx_mgmt = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Checkbox::Group {
                        values: main_values(),
                        all_values: all_main,
                        #[story(code = "move |next: Vec<String>| {\n    if next.iter().any(|v| v == \"manage-users\") {\n        management_values.set(\n            USER_MANAGEMENT_PERMISSIONS\n                .iter()\n                .map(|(val, _)| (*val).to_string())\n                .collect(),\n        );\n    } else if management_values.peek().len() == USER_MANAGEMENT_PERMISSIONS.len() {\n        management_values.set(Vec::new());\n    }\n    main_values.set(next);\n}")]
                        on_values_change: move |next: Vec<String>| {
                            let next_mgmt = if next.iter().any(|v| v == "manage-users") {
                                USER_MANAGEMENT_PERMISSIONS
                                    .iter()
                                    .map(|(val, _)| (*val).to_string())
                                    .collect()
                            } else if management_values.peek().len()
                                == USER_MANAGEMENT_PERMISSIONS.len()
                            {
                                Vec::new()
                            } else {
                                management_values.peek().clone()
                            };
                            management_values.set(next_mgmt.clone());
                            main_values.set(next.clone());
                            ctx_main.update_state(|s, log| {
                                let before = format_values_list(&s.main_values);
                                let after = format_values_list(&next);
                                s.main_values = next;
                                s.management_values = next_mgmt;
                                log.record_transition(0, "main_values_change", before, after, None);
                            });
                        },
                        class: GROUP_CLASS,
                        label {
                            class: LABEL_CLASS,
                            Checkbox {
                                parent: true,
                                indeterminate: !management_values().is_empty()
                                    && management_values().len()
                                        < USER_MANAGEMENT_PERMISSIONS.len(),
                                class: CHECKBOX_CLASS,
                                Checkbox::Indicator {
                                    class: INDICATOR_CLASS,
                                    ParentCheckboxIcon {}
                                }
                            }
                            "User Permissions"
                        }
                        div {
                            class: NESTED_LIST_CLASS,
                            label {
                                class: LABEL_CLASS,
                                Checkbox {
                                    value: "view-dashboard",
                                    class: CHECKBOX_CLASS,
                                    Checkbox::Indicator {
                                        class: INDICATOR_CLASS,
                                        Check { class: "size-3" }
                                    }
                                }
                                "View Dashboard"
                            }
                            label {
                                class: LABEL_CLASS,
                                Checkbox {
                                    value: "access-reports",
                                    class: CHECKBOX_CLASS,
                                    Checkbox::Indicator {
                                        class: INDICATOR_CLASS,
                                        Check { class: "size-3" }
                                    }
                                }
                                "Access Reports"
                            }
                            Checkbox::Group {
                                values: management_values(),
                                all_values: all_management,
                                #[story(code = "move |next: Vec<String>| {\n    let mut next_main = main_values.peek().clone();\n    if next.len() == USER_MANAGEMENT_PERMISSIONS.len() {\n        if !next_main.iter().any(|v| v == \"manage-users\") {\n            next_main.push(String::from(\"manage-users\"));\n        }\n    } else {\n        next_main.retain(|v| v != \"manage-users\");\n    }\n    main_values.set(next_main);\n    management_values.set(next);\n}")]
                                on_values_change: move |next: Vec<String>| {
                                    let mut next_main = main_values.peek().clone();
                                    if next.len() == USER_MANAGEMENT_PERMISSIONS.len() {
                                        if !next_main.iter().any(|v| v == "manage-users") {
                                            next_main.push(String::from("manage-users"));
                                        }
                                    } else {
                                        next_main.retain(|v| v != "manage-users");
                                    }
                                    main_values.set(next_main.clone());
                                    management_values.set(next.clone());
                                    ctx_mgmt.update_state(|s, log| {
                                        let before = format_values_list(&s.management_values);
                                        let after = format_values_list(&next);
                                        s.main_values = next_main;
                                        s.management_values = next;
                                        log.record_transition(
                                            0,
                                            "management_values_change",
                                            before,
                                            after,
                                            None,
                                        );
                                    });
                                },
                                class: GROUP_CLASS,
                                label {
                                    class: LABEL_CLASS,
                                    Checkbox {
                                        parent: true,
                                        class: CHECKBOX_CLASS,
                                        Checkbox::Indicator {
                                            class: INDICATOR_CLASS,
                                            ParentCheckboxIcon {}
                                        }
                                    }
                                    "Manage Users"
                                }
                                div {
                                    class: NESTED_LIST_CLASS,
                                    for (val, text) in USER_MANAGEMENT_PERMISSIONS {
                                        label {
                                            key: "{val}",
                                            class: LABEL_CLASS,
                                            Checkbox {
                                                value: val,
                                                class: CHECKBOX_CLASS,
                                                Checkbox::Indicator {
                                                    class: INDICATOR_CLASS,
                                                    Check { class: "size-3" }
                                                }
                                            }
                                            "{text}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("main"), format_values_list(&s.main_values)),
            (
                String::from("management"),
                format_values_list(&s.management_values),
            ),
        ]
    })
    .with_runtime_reset(|s| {
        s.main_values.clear();
        s.management_values.clear();
    })
    .erase()
}
