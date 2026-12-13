pub mod components;
pub mod runtime;

pub use ui_sdk::slider::{attrs, relationships, state, types};
pub use ui_sdk::slider::{attrs::*, relationships::*, state::*, types::*};

#[cfg(test)]
mod tests;

pub use self::{components::*, runtime::*};
pub use SliderRoot as Slider;

pub use self::{
    SliderRange as Range, SliderRangeProps as RangeProps, SliderRoot as Root,
    SliderRootProps as RootProps, SliderThumb as Thumb, SliderThumbLabel as ThumbLabel,
    SliderThumbLabelProps as ThumbLabelProps, SliderThumbProps as ThumbProps, SliderTick as Tick,
    SliderTickLabel as TickLabel, SliderTickLabelProps as TickLabelProps,
    SliderTickProps as TickProps, SliderTrack as Track, SliderTrackProps as TrackProps,
};
