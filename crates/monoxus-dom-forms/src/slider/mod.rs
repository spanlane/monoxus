pub mod components;
pub mod runtime;

pub use ui_sdk::slider::{attrs, relationships, state, types};
pub use ui_sdk::slider::{attrs::*, relationships::*, state::*, types::*};

#[cfg(test)]
mod tests;

pub use self::{components::*, runtime::*};
pub use SliderRoot as Slider;

pub use self::{
    SliderControl as Control, SliderControlProps as ControlProps, SliderIndicator as Indicator,
    SliderIndicatorProps as IndicatorProps, SliderLabel as Label, SliderLabelProps as LabelProps,
    SliderMark as Mark, SliderMarkLabel as MarkLabel, SliderMarkLabelProps as MarkLabelProps,
    SliderMarkProps as MarkProps, SliderRoot as Root, SliderRootProps as RootProps,
    SliderThumb as Thumb, SliderThumbLabel as ThumbLabel, SliderThumbLabelProps as ThumbLabelProps,
    SliderThumbProps as ThumbProps, SliderTrack as Track, SliderTrackProps as TrackProps,
};
pub use self::components::{SliderValue as Value, SliderValueProps as ValueProps};
pub use self::types::{
    OptionalSliderValue as OptionalThumbValue, SliderValue as ThumbValue,
};
