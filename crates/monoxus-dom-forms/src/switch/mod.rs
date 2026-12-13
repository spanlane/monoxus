pub mod components;
pub mod runtime;

pub use ui_sdk::switch::{attrs, relationships, state, types};
pub use ui_sdk::switch::{attrs::*, relationships::*, state::*, types::*};

pub use self::{components::*, runtime::*};

pub use self::{
    SwitchRoot as Root, SwitchRootProps as RootProps, SwitchThumb as Thumb,
    SwitchThumbProps as ThumbProps,
};
