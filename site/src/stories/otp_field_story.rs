use dioxus::prelude::*;
use monoxus::OtpField;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const FIELD_CLASS: &str = "flex w-full max-w-80 flex-col gap-1.5";
const LABEL_CLASS: &str = "text-sm font-semibold text-foreground select-none";
const ROOT_CLASS: &str = "relative flex items-center gap-2";
const INVALID_ROOT_CLASS: &str = "relative flex items-center gap-2 data-[invalid]:animate-shake";
const GROUP_CLASS: &str = "flex items-center gap-2";
const INPUT_CLASS: &str = "flex size-10 items-center justify-center rounded-input border border-border-input bg-background text-base font-medium text-foreground shadow-mini select-none transition-colors data-[active]:border-foreground data-[active]:ring-2 data-[active]:ring-foreground/20 data-[invalid]:border-destructive data-[invalid]:ring-destructive/20 data-[disabled]:cursor-not-allowed data-[disabled]:opacity-50";
const SEPARATOR_CLASS: &str = "h-px w-4 shrink-0 bg-border-input-hover";
const DESCRIPTION_CLASS: &str = "text-sm text-muted-foreground";
const FEEDBACK_CLASS: &str = "min-h-5 text-xs font-medium text-destructive";

/// Returns all 5 `OTP Field` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        otp_field_story(),
        otp_field_alphanumeric_story(),
        otp_field_grouped_story(),
        otp_field_custom_sanitize_story(),
        otp_field_password_story(),
    ]
}

fn format_inspector_value(value: &str) -> String {
    if value.is_empty() {
        String::from("empty")
    } else {
        value.to_string()
    }
}

// ---------------------------------------------------------------------------
// 1. otp-field (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct OtpFieldStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Verification code",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Required", library_value = false, category = "State"))]
    pub required: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub invalid: bool,
    /// Live entered code (State Inspector only).
    pub live_value: String,
    /// Last completed code (State Inspector only).
    pub last_completed: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for OtpFieldStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Verification code"),
            disabled: false,
            read_only: false,
            required: false,
            invalid: false,
            live_value: String::new(),
            last_completed: String::new(),
            change_count: 0,
        }
    }
}

pub fn otp_field_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "otp-field",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Six-slot numeric verification code input with label pairing, helper description, paste support, and keyboard navigation.",
            component_name: "OTP Field",
            source_file: "ui/monoxus/site/src/stories/otp_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        OtpFieldStoryState::default(),
        story_rsx! {
            state: |state: &OtpFieldStoryState, ctx|
            imports: [
                "use monoxus::OtpField;",
            ],
            preamble: {
                const OTP_LENGTH: usize = 6;
            },
            stage_setup: {
                let ctx_change = ctx.clone();
                let ctx_complete = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: FIELD_CLASS,
                        label {
                            r#for: "otp-hero",
                            class: LABEL_CLASS,
                            "{state.label}"
                        }
                        OtpField {
                            input_id: "otp-hero",
                            length: OTP_LENGTH,
                            aria_describedby: "otp-hero-desc",
                            #[story(default = false)]
                            disabled: state.disabled,
                            #[story(default = false)]
                            read_only: state.read_only,
                            #[story(default = false)]
                            required: state.required,
                            #[story(default_if = !state.invalid, code = "true")]
                            invalid: state.invalid.then_some(true),
                            class: ROOT_CLASS,
                            #[story(stage)]
                            on_value_change: move |next: String| {
                                ctx_change.update_state(|s, log| {
                                    let before = s.live_value.clone();
                                    s.live_value = next.clone();
                                    s.change_count += 1;
                                    log.record_transition(
                                        0,
                                        "value_change",
                                        before,
                                        next,
                                        None,
                                    );
                                });
                            },
                            #[story(stage)]
                            on_value_complete: move |completed: String| {
                                ctx_complete.update_state(|s, log| {
                                    let before = s.last_completed.clone();
                                    s.last_completed = completed.clone();
                                    log.record_transition(
                                        0,
                                        "value_complete",
                                        before,
                                        completed,
                                        None,
                                    );
                                });
                            },
                            for index in 0..OTP_LENGTH {
                                OtpField::Input {
                                    index,
                                    class: INPUT_CLASS,
                                }
                            }
                        }
                        p {
                            id: "otp-hero-desc",
                            class: DESCRIPTION_CLASS,
                            "Enter the 6-digit code we sent to your device."
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), format_inspector_value(&s.live_value)),
            (
                String::from("completed"),
                format_inspector_value(&s.last_completed),
            ),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value.clear();
        s.last_completed.clear();
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. otp-field-alphanumeric (Alphanumeric verification codes)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct OtpFieldAlphanumericStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live entered code (State Inspector only).
    pub live_value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

pub fn otp_field_alphanumeric_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "otp-field-alphanumeric",
            title: "Alphanumeric verification codes",
            category: STORY_CATEGORY,
            description: "Accepts letters and digits using alphanumeric validation while filtering punctuation and symbols.",
            component_name: "OTP Field",
            source_file: "ui/monoxus/site/src/stories/otp_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        OtpFieldAlphanumericStoryState::default(),
        story_rsx! {
            state: |state: &OtpFieldAlphanumericStoryState, ctx|
            imports: [
                "use monoxus::OtpField;",
            ],
            preamble: {
                const OTP_LENGTH: usize = 6;
            },
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: FIELD_CLASS,
                        label {
                            r#for: "otp-alphanumeric",
                            class: LABEL_CLASS,
                            "Recovery code"
                        }
                        OtpField {
                            input_id: "otp-alphanumeric",
                            length: OTP_LENGTH,
                            validation_type: OtpField::ValidationType::Alphanumeric,
                            aria_describedby: "otp-alphanumeric-desc",
                            #[story(default = false)]
                            disabled: state.disabled,
                            class: ROOT_CLASS,
                            #[story(stage)]
                            on_value_change: move |next: String| {
                                ctx_change.update_state(|s, log| {
                                    let before = s.live_value.clone();
                                    s.live_value = next.clone();
                                    s.change_count += 1;
                                    log.record_transition(0, "value_change", before, next, None);
                                });
                            },
                            for index in 0..OTP_LENGTH {
                                OtpField::Input {
                                    index,
                                    class: INPUT_CLASS,
                                }
                            }
                        }
                        p {
                            id: "otp-alphanumeric-desc",
                            class: DESCRIPTION_CLASS,
                            "Enter the 6-character recovery code, such as "
                            code { class: "font-mono text-foreground", "A7C9XZ" }
                            "."
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), format_inspector_value(&s.live_value)),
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
// 3. otp-field-grouped (Grouped layouts)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct OtpFieldGroupedStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live entered code (State Inspector only).
    pub live_value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

pub fn otp_field_grouped_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "otp-field-grouped",
            title: "Grouped layouts",
            category: STORY_CATEGORY,
            description: "Splits six verification slots into two visual groups of three separated by OtpField::Separator.",
            component_name: "OTP Field",
            source_file: "ui/monoxus/site/src/stories/otp_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        OtpFieldGroupedStoryState::default(),
        story_rsx! {
            state: |state: &OtpFieldGroupedStoryState, ctx|
            imports: [
                "use monoxus::OtpField;",
            ],
            preamble: {
                const OTP_LENGTH: usize = 6;
            },
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: FIELD_CLASS,
                        label {
                            r#for: "otp-grouped",
                            class: LABEL_CLASS,
                            "Verification code"
                        }
                        OtpField {
                            input_id: "otp-grouped",
                            length: OTP_LENGTH,
                            aria_describedby: "otp-grouped-desc",
                            #[story(default = false)]
                            disabled: state.disabled,
                            class: ROOT_CLASS,
                            #[story(stage)]
                            on_value_change: move |next: String| {
                                ctx_change.update_state(|s, log| {
                                    let before = s.live_value.clone();
                                    s.live_value = next.clone();
                                    s.change_count += 1;
                                    log.record_transition(0, "value_change", before, next, None);
                                });
                            },
                            div {
                                class: GROUP_CLASS,
                                for index in 0..3 {
                                    OtpField::Input {
                                        index,
                                        class: INPUT_CLASS,
                                    }
                                }
                            }
                            OtpField::Separator {
                                class: SEPARATOR_CLASS,
                            }
                            div {
                                class: GROUP_CLASS,
                                for index in 3..OTP_LENGTH {
                                    OtpField::Input {
                                        index,
                                        class: INPUT_CLASS,
                                    }
                                }
                            }
                        }
                        p {
                            id: "otp-grouped-desc",
                            class: DESCRIPTION_CLASS,
                            "Enter the 6-digit code split into two 3-digit groups."
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), format_inspector_value(&s.live_value)),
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
// 4. otp-field-custom-sanitize (Custom normalization)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct OtpFieldCustomSanitizeStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live normalized code (State Inspector only).
    pub live_value: String,
    /// Last rejected raw input (State Inspector only).
    pub last_invalid: String,
    /// Number of invalid input rejections observed (State Inspector only).
    pub invalid_count: u32,
}

pub fn otp_field_custom_sanitize_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "otp-field-custom-sanitize",
            title: "Custom normalization",
            category: STORY_CATEGORY,
            description: "Normalizes alphanumeric input to uppercase and announces rejected characters with shake animation and polite live-region feedback.",
            component_name: "OTP Field",
            source_file: "ui/monoxus/site/src/stories/otp_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        OtpFieldCustomSanitizeStoryState::default(),
        story_rsx! {
            state: |state: &OtpFieldCustomSanitizeStoryState, ctx|
            imports: [
                "use monoxus::OtpField;",
            ],
            preamble: {
                const OTP_LENGTH: usize = 6;
            },
            stage_setup: {
                let mut invalid_message = use_signal(|| Option::<String>::None);
                let ctx_change = ctx.clone();
                let ctx_invalid = ctx.clone();
                let current_invalid_msg = invalid_message();
                let is_invalid = current_invalid_msg.is_some();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: FIELD_CLASS,
                        label {
                            r#for: "otp-custom-sanitize",
                            class: LABEL_CLASS,
                            "Invite code"
                        }
                        OtpField {
                            input_id: "otp-custom-sanitize",
                            length: OTP_LENGTH,
                            validation_type: OtpField::ValidationType::Alphanumeric,
                            normalize_value: |value: String| value.to_uppercase(),
                            #[story(stage)]
                            invalid: is_invalid.then_some(true),
                            aria_describedby: "otp-custom-sanitize-desc",
                            #[story(default = false)]
                            disabled: state.disabled,
                            class: INVALID_ROOT_CLASS,
                            #[story(stage)]
                            on_value_change: move |next: String| {
                                invalid_message.set(None);
                                ctx_change.update_state(|s, log| {
                                    let before = s.live_value.clone();
                                    s.live_value = next.clone();
                                    log.record_transition(0, "value_change", before, next, None);
                                });
                            },
                            #[story(stage)]
                            on_value_invalid: move |raw: String| {
                                invalid_message.set(Some(format!(
                                    "Only letters and numbers are allowed (rejected \"{raw}\")."
                                )));
                                ctx_invalid.update_state(|s, log| {
                                    let before = s.last_invalid.clone();
                                    s.last_invalid = raw.clone();
                                    s.invalid_count += 1;
                                    log.record_transition(0, "value_invalid", before, raw, None);
                                });
                            },
                            for index in 0..OTP_LENGTH {
                                OtpField::Input {
                                    index,
                                    class: INPUT_CLASS,
                                }
                            }
                        }
                        p {
                            id: "otp-custom-sanitize-desc",
                            class: DESCRIPTION_CLASS,
                            "Letters are automatically converted to uppercase."
                        }
                        #[story(stage)]
                        p {
                            "aria-live": "polite",
                            role: "status",
                            class: FEEDBACK_CLASS,
                            {current_invalid_msg.unwrap_or_default()}
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), format_inspector_value(&s.live_value)),
            (
                String::from("last_invalid"),
                format_inspector_value(&s.last_invalid),
            ),
            (String::from("invalid_events"), s.invalid_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value.clear();
        s.last_invalid.clear();
        s.invalid_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 5. otp-field-password (Masked entry)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct OtpFieldPasswordStoryState {
    #[story(control(label = "Mask", library_value = false, category = "Behavior"))]
    pub mask: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live entered code (State Inspector only).
    pub live_value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for OtpFieldPasswordStoryState {
    fn default() -> Self {
        Self {
            mask: true,
            disabled: false,
            live_value: String::new(),
            change_count: 0,
        }
    }
}

pub fn otp_field_password_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "otp-field-password",
            title: "Masked entry",
            category: STORY_CATEGORY,
            description: "Obscures entered verification code characters with a mask glyph for privacy on shared screens.",
            component_name: "OTP Field",
            source_file: "ui/monoxus/site/src/stories/otp_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        OtpFieldPasswordStoryState::default(),
        story_rsx! {
            state: |state: &OtpFieldPasswordStoryState, ctx|
            imports: [
                "use monoxus::OtpField;",
            ],
            preamble: {
                const OTP_LENGTH: usize = 6;
            },
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: FIELD_CLASS,
                        label {
                            r#for: "otp-password",
                            class: LABEL_CLASS,
                            "Access code"
                        }
                        OtpField {
                            input_id: "otp-password",
                            length: OTP_LENGTH,
                            #[story(default = false)]
                            mask: state.mask,
                            aria_describedby: "otp-password-desc",
                            #[story(default = false)]
                            disabled: state.disabled,
                            class: ROOT_CLASS,
                            #[story(stage)]
                            on_value_change: move |next: String| {
                                ctx_change.update_state(|s, log| {
                                    let before = s.live_value.clone();
                                    s.live_value = next.clone();
                                    s.change_count += 1;
                                    log.record_transition(0, "value_change", before, next, None);
                                });
                            },
                            for index in 0..OTP_LENGTH {
                                OtpField::Input {
                                    index,
                                    class: INPUT_CLASS,
                                }
                            }
                        }
                        p {
                            id: "otp-password-desc",
                            class: DESCRIPTION_CLASS,
                            "Use mask to obscure the code on shared screens."
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), format_inspector_value(&s.live_value)),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value.clear();
        s.change_count = 0;
    })
    .erase()
}
