use dioxus::prelude::*;
use ui_sdk::meter::{
    MeterIndicatorAttributes, MeterLabelAttributes, MeterRelationships, MeterRootAttributes,
    MeterState, MeterTrackAttributes, MeterValueAttributes,
};

#[derive(Clone, PartialEq)]
pub struct MeterRuntime {
    state: MeterState,
    relationships: MeterRelationships,
    aria_valuetext: Option<String>,
}

impl MeterRuntime {
    pub fn new(
        state: MeterState,
        relationships: MeterRelationships,
        aria_valuetext: Option<String>,
    ) -> Self {
        Self {
            state,
            relationships,
            aria_valuetext,
        }
    }

    pub fn state(&self) -> MeterState {
        self.state
    }

    pub fn relationships(&self) -> &MeterRelationships {
        &self.relationships
    }

    pub fn clamped_percentage(&self) -> f64 {
        self.state.clamped_percentage()
    }

    pub fn formatted_value(&self) -> String {
        self.state.default_formatted_value()
    }

    pub fn aria_valuetext(&self) -> Option<&str> {
        self.aria_valuetext.as_deref()
    }

    pub fn root_attributes(&self, label_id: Option<String>) -> MeterRootAttributes {
        self.state.root_attributes(
            self.relationships.root_id().to_owned(),
            label_id,
            self.aria_valuetext.clone(),
        )
    }

    pub fn label_attributes(&self) -> MeterLabelAttributes {
        MeterLabelAttributes::new(self.relationships.label_id().to_owned())
    }

    pub fn track_attributes(&self) -> MeterTrackAttributes {
        MeterTrackAttributes::new(self.relationships.track_id().to_owned())
    }

    pub fn indicator_attributes(&self) -> MeterIndicatorAttributes {
        self.state
            .indicator_attributes(self.relationships.indicator_id().to_owned())
    }

    pub fn value_attributes(&self) -> MeterValueAttributes {
        MeterValueAttributes::new(self.relationships.value_id().to_owned())
    }
}

#[derive(Clone)]
pub struct MeterContext {
    pub state: Signal<MeterState>,
    pub relationships: MeterRelationships,
    pub label_id: Signal<Option<String>>,
    pub aria_valuetext: Signal<Option<String>>,
}

impl MeterContext {
    pub fn new(
        state: Signal<MeterState>,
        relationships: MeterRelationships,
        label_id: Signal<Option<String>>,
        aria_valuetext: Signal<Option<String>>,
    ) -> Self {
        Self {
            state,
            relationships,
            label_id,
            aria_valuetext,
        }
    }

    pub fn state(&self) -> MeterState {
        *self.state.read()
    }

    pub fn relationships(&self) -> &MeterRelationships {
        &self.relationships
    }

    pub fn clamped_percentage(&self) -> f64 {
        self.state.read().clamped_percentage()
    }

    pub fn formatted_value(&self) -> String {
        self.state.read().default_formatted_value()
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

    pub fn root_attrs(&self) -> MeterRootAttributes {
        self.state.read().root_attributes(
            self.relationships.root_id().to_owned(),
            self.label_id.read().clone(),
            self.aria_valuetext.read().clone(),
        )
    }

    pub fn label_attrs(&self) -> MeterLabelAttributes {
        MeterLabelAttributes::new(self.relationships.label_id().to_owned())
    }

    pub fn track_attrs(&self) -> MeterTrackAttributes {
        MeterTrackAttributes::new(self.relationships.track_id().to_owned())
    }

    pub fn indicator_attrs(&self) -> MeterIndicatorAttributes {
        self.state
            .read()
            .indicator_attributes(self.relationships.indicator_id().to_owned())
    }

    pub fn value_attrs(&self) -> MeterValueAttributes {
        MeterValueAttributes::new(self.relationships.value_id().to_owned())
    }
}

pub fn use_meter_runtime(
    state: MeterState,
    relationships: MeterRelationships,
    aria_valuetext: Option<String>,
) -> MeterRuntime {
    MeterRuntime::new(state, relationships, aria_valuetext)
}

pub fn use_meter_context() -> MeterContext {
    use_context::<MeterContext>()
}

pub fn try_use_meter_context() -> Option<MeterContext> {
    try_consume_context::<MeterContext>()
}
