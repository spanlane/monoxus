#[allow(dead_code)]
#[path = "../common/mod.rs"]
mod common;

#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "../fixtures/scenarios/alert_dialog.rs"]
pub(crate) mod playground_alert_dialog;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "../fixtures/scenarios/dialog.rs"]
pub(crate) mod playground_dialog;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "../fixtures/scenarios/popover.rs"]
pub(crate) mod playground_popover;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "../fixtures/scenarios/toast_page.rs"]
pub(crate) mod playground_toast;
#[cfg(feature = "native")]
#[allow(dead_code, unused_imports)]
#[path = "../fixtures/scenarios/tooltip.rs"]
pub(crate) mod playground_tooltip;

#[cfg(feature = "native")]
mod playground_fixtures {
    pub(crate) use super::{playground_alert_dialog, playground_dialog, playground_popover, playground_toast, playground_tooltip};
}

mod alert_dialog;
mod detached_handles;
mod dialog;
mod drawer;
mod floating_test;
mod nesting;
mod popover;
mod preview_card;
mod toast;
mod tooltip;
