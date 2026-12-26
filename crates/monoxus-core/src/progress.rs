use dioxus::prelude::*;
use ui_sdk::progress::{
    Progress, ProgressIndicatorAttributes, ProgressLabelAttributes, ProgressRootAttributes,
    ProgressTrackAttributes, ProgressValueAttributes,
};

pub use crate::foundation::compose::{
    MountedHandle as ProgressMountedHandle, compose_part_event_handlers, compose_part_refs,
};

#[derive(Clone, PartialEq)]
pub struct ProgressRuntime {
    progress: Progress,
    loaded_state_alias: bool,
}

impl ProgressRuntime {
    pub fn new(progress: Progress, loaded_state_alias: bool) -> Self {
        Self {
            progress,
            loaded_state_alias,
        }
    }

    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    pub fn min(&self) -> f64 {
        self.progress.min()
    }

    pub fn percentage(&self) -> Option<f64> {
        self.progress.percentage()
    }

    pub fn root(&self, value_label: Option<String>) -> ProgressRootAttributes {
        self.progress.root(value_label, self.loaded_state_alias)
    }

    pub fn indicator(&self) -> ProgressIndicatorAttributes {
        self.progress.indicator(self.loaded_state_alias)
    }

    pub fn formatted_value(&self) -> Option<String> {
        self.progress.default_value_label()
    }

    pub fn track_attrs(&self) -> ProgressTrackAttributes {
        self.progress.track(self.loaded_state_alias)
    }

    pub fn label_attrs(&self) -> ProgressLabelAttributes {
        self.progress.label(self.loaded_state_alias)
    }

    pub fn value_attrs(&self) -> ProgressValueAttributes {
        self.progress.value_attrs(self.loaded_state_alias)
    }

    pub fn report_diagnostics(&self) {
        #[cfg(debug_assertions)]
        for issue in self.progress.validation_issues() {
            match issue {
                ui_sdk::progress::ProgressValidation::InvalidMin => {
                    crate::foundation::diagnostics::warn_invalid_prop(
                        "Progress",
                        "min",
                        "min must be finite; using 0",
                    );
                }
                ui_sdk::progress::ProgressValidation::InvalidMax => {
                    crate::foundation::diagnostics::warn_invalid_prop(
                        "Progress",
                        "max",
                        "max must be finite and greater than min; using fallback max",
                    );
                }
                ui_sdk::progress::ProgressValidation::InvalidValue => {
                    crate::foundation::diagnostics::warn_invalid_prop(
                        "Progress",
                        "value",
                        "value must be finite and between min and max; treating as indeterminate",
                    );
                }
            }
        }
    }
}

#[derive(Clone)]
pub struct ProgressContext {
    pub runtime: Signal<ProgressRuntime>,
    pub label_id: Signal<Option<String>>,
    pub has_track: Signal<bool>,
}

impl ProgressContext {
    pub fn new(
        runtime: Signal<ProgressRuntime>,
        label_id: Signal<Option<String>>,
        has_track: Signal<bool>,
    ) -> Self {
        Self {
            runtime,
            label_id,
            has_track,
        }
    }

    pub fn runtime(&self) -> ProgressRuntime {
        self.runtime.read().clone()
    }

    pub fn formatted_value(&self) -> Option<String> {
        self.runtime.read().formatted_value()
    }

    pub fn track_attrs(&self) -> ProgressTrackAttributes {
        self.runtime.read().track_attrs()
    }

    pub fn label_attrs(&self) -> ProgressLabelAttributes {
        self.runtime.read().label_attrs()
    }

    pub fn value_attrs(&self) -> ProgressValueAttributes {
        self.runtime.read().value_attrs()
    }

    pub fn register_label_id(&self, id: String) {
        let mut label_id = self.label_id;
        if let Ok(mut slot) = label_id.try_write()
            && slot.as_deref() != Some(id.as_str())
        {
            *slot = Some(id);
        }
    }

    pub fn unregister_label_id(&self, id: &str) {
        let mut label_id = self.label_id;
        if let Ok(mut slot) = label_id.try_write()
            && slot.as_deref() == Some(id)
        {
            *slot = None;
        }
    }
}

pub fn use_progress_context() -> ProgressContext {
    use_context::<ProgressContext>()
}

pub fn try_use_progress_context() -> Option<ProgressContext> {
    try_consume_context::<ProgressContext>()
}

pub fn use_progress_runtime(progress: Progress, loaded_state_alias: bool) -> ProgressRuntime {
    ProgressRuntime::new(progress, loaded_state_alias)
}
