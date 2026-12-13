#[allow(dead_code)]
mod common;

#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "fixtures/scenarios/alert_dialog.rs"]
pub(crate) mod playground_alert_dialog;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "fixtures/scenarios/dialog.rs"]
pub(crate) mod playground_dialog;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "fixtures/scenarios/popover.rs"]
pub(crate) mod playground_popover;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports, unused)]
#[path = "fixtures/scenarios/select/mod.rs"]
pub(crate) mod playground_select;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "fixtures/scenarios/toast_page.rs"]
pub(crate) mod playground_toast;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "fixtures/scenarios/tooltip.rs"]
pub(crate) mod playground_tooltip;

#[cfg(feature = "native")]
mod playground_fixtures {
    pub(crate) use super::{
        playground_alert_dialog, playground_dialog, playground_popover, playground_select,
        playground_toast, playground_tooltip,
    };
}

mod dialog;
mod positioned_overlay;

mod drawer_test;
mod hover_card_test;
mod overlay_nesting_test;
mod popover_test;
mod toast_test;
mod tooltip_test;

#[cfg(feature = "native")]
mod native_data_gesture_test;
#[cfg(feature = "native")]
mod native_overlay_test;
