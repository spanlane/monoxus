#[allow(dead_code)]
mod common;

#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "fixtures/scenarios/accordion.rs"]
pub(crate) mod playground_accordion;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "fixtures/scenarios/collapsible.rs"]
pub(crate) mod playground_collapsible;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "fixtures/scenarios/tabs.rs"]
pub(crate) mod playground_tabs;

#[cfg(feature = "native")]
mod playground_fixtures {
    pub(crate) use super::{playground_accordion, playground_collapsible, playground_tabs};
}

mod accordion;
mod tabs;

mod accessible_icon_test;
mod aspect_ratio_test;
mod avatar_test;
mod carousel_test;
mod collapsible_test;
mod navigation_menu_test;
mod pagination_test;
mod resizable_test;
mod scroll_area_test;
mod separator_test;
mod visually_hidden_test;

#[cfg(feature = "native")]
mod native_accordion_test;
#[cfg(feature = "native")]
mod native_non_floating_test;
