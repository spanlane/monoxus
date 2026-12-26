use dioxus::prelude::*;
use monoxus::Field;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const FIELD_CLASS: &str = "group/field flex w-full max-w-64 flex-col items-start gap-1 data-[orientation=horizontal]:grid data-[orientation=horizontal]:max-w-md data-[orientation=horizontal]:grid-cols-[6rem_minmax(0,1fr)] data-[orientation=horizontal]:items-center data-[orientation=horizontal]:gap-x-4 data-[orientation=horizontal]:gap-y-1 sm:data-[orientation=responsive]:grid sm:data-[orientation=responsive]:max-w-md sm:data-[orientation=responsive]:grid-cols-[6rem_minmax(0,1fr)] sm:data-[orientation=responsive]:items-center sm:data-[orientation=responsive]:gap-x-4 sm:data-[orientation=responsive]:gap-y-1";
const FIELDSET_CLASS: &str = "flex w-full max-w-64 flex-col gap-4 border-0 p-0";
const LEGEND_CLASS: &str = "w-full border-b border-border-card pb-2 text-base font-semibold tracking-tight text-foreground data-[variant=label]:border-b-0 data-[variant=label]:pb-0 data-[variant=label]:text-sm data-[variant=label]:font-medium";
const LABEL_CLASS: &str = "text-sm font-medium text-foreground data-[disabled]:opacity-50";
const INPUT_CLASS: &str = "h-9 w-full rounded-input border border-border-input bg-background px-3 text-sm text-foreground placeholder:text-muted-foreground outline-none transition-colors focus-visible:border-foreground focus-visible:ring-2 focus-visible:ring-foreground/20 data-[invalid]:border-destructive data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const DESCRIPTION_CLASS: &str = "text-sm text-muted-foreground data-[disabled]:opacity-50 group-data-[orientation=horizontal]/field:col-start-2 sm:group-data-[orientation=responsive]/field:col-start-2";
const ERROR_CLASS: &str = "text-sm text-destructive group-data-[orientation=horizontal]/field:col-start-2 sm:group-data-[orientation=responsive]/field:col-start-2";

/// Field layout orientation mapped to `Field::Orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum FieldOrientationChoice {
    #[default]
    Vertical,
    Horizontal,
    Responsive,
}

impl FieldOrientationChoice {
    pub const fn to_orientation(self) -> Field::Orientation {
        match self {
            Self::Vertical => Field::Orientation::Vertical,
            Self::Horizontal => Field::Orientation::Horizontal,
            Self::Responsive => Field::Orientation::Responsive,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Field::Orientation::{}", self.rsx_variant())
    }
}

/// Field constraint validation timing mapped to `Field::ValidationMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum FieldValidationModeChoice {
    #[default]
    OnSubmit,
    OnBlur,
    OnChange,
}

impl FieldValidationModeChoice {
    pub const fn to_mode(self) -> Field::ValidationMode {
        match self {
            Self::OnSubmit => Field::ValidationMode::OnSubmit,
            Self::OnBlur => Field::ValidationMode::OnBlur,
            Self::OnChange => Field::ValidationMode::OnChange,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Field::ValidationMode::{}", self.rsx_variant())
    }
}

/// Field legend styling variant mapped to `Field::LegendVariant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum FieldLegendVariantChoice {
    #[default]
    Legend,
    Label,
}

impl FieldLegendVariantChoice {
    pub const fn to_variant(self) -> Field::LegendVariant {
        match self {
            Self::Legend => Field::LegendVariant::Legend,
            Self::Label => Field::LegendVariant::Label,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Field::LegendVariant::{}", self.rsx_variant())
    }
}

/// Returns both `Field` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![field_story(), field_fieldset_story()]
}

// ---------------------------------------------------------------------------
// 1. field (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct FieldStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Name",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub invalid: bool,
    #[story(control(label = "Required", library_value = false, category = "State"))]
    pub required: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(
        label = "Orientation",
        library_value = FieldOrientationChoice::Vertical,
        category = "Behavior"
    ))]
    pub orientation: FieldOrientationChoice,
    #[story(control(
        label = "Validation Mode",
        library_value = FieldValidationModeChoice::OnSubmit,
        category = "Behavior"
    ))]
    pub validation_mode: FieldValidationModeChoice,
    /// Live control value (State Inspector only).
    pub live_value: String,
    /// Number of value updates observed (State Inspector only).
    pub change_count: u32,
}

impl Default for FieldStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Name"),
            disabled: false,
            invalid: false,
            required: true,
            read_only: false,
            orientation: FieldOrientationChoice::Vertical,
            validation_mode: FieldValidationModeChoice::OnBlur,
            live_value: String::new(),
            change_count: 0,
        }
    }
}

pub fn field_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "field",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Accessible form field pairing a label, required input control, constraint error message, and helper description.",
            component_name: "Field",
            source_file: "ui/monoxus/site/src/stories/field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        FieldStoryState::default(),
        story_rsx! {
            state: |state: &FieldStoryState, ctx|
            imports: [
                "use monoxus::Field;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Field {
                        name: "name",
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        invalid: state.invalid,
                        #[story(default = false)]
                        required: state.required,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(
                            default_if = state.orientation == FieldOrientationChoice::Vertical,
                            code = state.orientation.rsx_expr()
                        )]
                        orientation: state.orientation.to_orientation(),
                        #[story(
                            default_if = state.validation_mode == FieldValidationModeChoice::OnSubmit,
                            code = state.validation_mode.rsx_expr()
                        )]
                        validation_mode: state.validation_mode.to_mode(),
                        class: FIELD_CLASS,
                        Field::Label {
                            class: LABEL_CLASS,
                            "{state.label}"
                        }
                        Field::Control {
                            placeholder: "Required",
                            class: INPUT_CLASS,
                            #[story(stage)]
                            on_value_change: move |next: String| {
                                ctx_val.update_state(|s, log| {
                                    let before = s.live_value.clone();
                                    s.live_value = next.clone();
                                    s.change_count += 1;
                                    log.record_transition(0, "value_change", before, next, None);
                                });
                            },
                        }
                        Field::Error {
                            r#match: Field::ErrorMatch::ValueMissing,
                            class: ERROR_CLASS,
                            "Please enter your name"
                        }
                        Field::Description {
                            class: DESCRIPTION_CLASS,
                            "Visible on your profile"
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (
                String::from("value"),
                if s.live_value.is_empty() {
                    String::from("empty")
                } else {
                    s.live_value.clone()
                },
            ),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value.clear();
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. field-fieldset (Fieldset)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct FieldsetStoryState {
    #[story(control(
        label = "Legend",
        binding = "children",
        library_value = "Billing details",
        category = "Content"
    ))]
    pub legend_label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub invalid: bool,
    #[story(control(
        label = "Legend Variant",
        library_value = FieldLegendVariantChoice::Legend,
        category = "Behavior"
    ))]
    pub legend_variant: FieldLegendVariantChoice,
    /// Live company value (State Inspector only).
    pub company: String,
    /// Live tax ID value (State Inspector only).
    pub tax_id: String,
}

impl Default for FieldsetStoryState {
    fn default() -> Self {
        Self {
            legend_label: String::from("Billing details"),
            disabled: false,
            invalid: false,
            legend_variant: FieldLegendVariantChoice::Legend,
            company: String::new(),
            tax_id: String::new(),
        }
    }
}

pub fn field_fieldset_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "field-fieldset",
            title: "Fieldset",
            category: STORY_CATEGORY,
            description: "Semantic Field::Set container with an accessible Field::Legend grouping related billing fields.",
            component_name: "Field",
            source_file: "ui/monoxus/site/src/stories/field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        FieldsetStoryState::default(),
        story_rsx! {
            state: |state: &FieldsetStoryState, ctx|
            imports: [
                "use monoxus::Field;",
            ],
            stage_setup: {
                let ctx_company = ctx.clone();
                let ctx_tax = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Field::Set {
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        invalid: state.invalid,
                        class: FIELDSET_CLASS,
                        Field::Legend {
                            #[story(
                                default_if = state.legend_variant == FieldLegendVariantChoice::Legend,
                                code = state.legend_variant.rsx_expr()
                            )]
                            variant: state.legend_variant.to_variant(),
                            class: LEGEND_CLASS,
                            "{state.legend_label}"
                        }
                        Field {
                            name: "company",
                            class: FIELD_CLASS,
                            Field::Label {
                                class: LABEL_CLASS,
                                "Company"
                            }
                            Field::Control {
                                placeholder: "Enter company name",
                                class: INPUT_CLASS,
                                #[story(stage)]
                                on_value_change: move |next: String| {
                                    ctx_company.update_state(|s, log| {
                                        let before = s.company.clone();
                                        s.company = next.clone();
                                        log.record_transition(0, "company_change", before, next, None);
                                    });
                                },
                            }
                        }
                        Field {
                            name: "tax-id",
                            class: FIELD_CLASS,
                            Field::Label {
                                class: LABEL_CLASS,
                                "Tax ID"
                            }
                            Field::Control {
                                placeholder: "Enter fiscal number",
                                class: INPUT_CLASS,
                                #[story(stage)]
                                on_value_change: move |next: String| {
                                    ctx_tax.update_state(|s, log| {
                                        let before = s.tax_id.clone();
                                        s.tax_id = next.clone();
                                        log.record_transition(0, "tax_id_change", before, next, None);
                                    });
                                },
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
            (
                String::from("company"),
                if s.company.is_empty() {
                    String::from("empty")
                } else {
                    s.company.clone()
                },
            ),
            (
                String::from("tax_id"),
                if s.tax_id.is_empty() {
                    String::from("empty")
                } else {
                    s.tax_id.clone()
                },
            ),
        ]
    })
    .with_runtime_reset(|s| {
        s.company.clear();
        s.tax_id.clear();
    })
    .erase()
}
