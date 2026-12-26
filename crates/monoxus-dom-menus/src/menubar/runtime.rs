use std::ops::Deref;

use dioxus::prelude::*;
use monoxus_core::menubar::{
    MenubarMenuHandles as CoreMenubarMenuHandles,
    MenubarRuntimeContext as CoreMenubarRuntimeContext,
};
pub use monoxus_core::menubar::MenubarSingleMenuContext;

use monoxus_dom_foundation::foundation::{
    host::dom_host,
    shared::Direction,
    state::ControllableSignal,
};

use crate::menu::{MenuOpenFocusTarget, MenuPopupInstantReason, MenuSurfaceRuntime};

use ui_sdk::menubar::MenubarState;

use super::{relationships::MenubarRelationships, types::MenubarMenuEntry};

#[derive(Clone)]
pub struct MenubarMenuHandles {
    pub value: String,
    pub skip_exit_animation: Signal<bool>,
    pub ignore_close_auto_focus: Signal<bool>,
    pub open_focus_target: Signal<MenuOpenFocusTarget>,
    pub instant_reason: Signal<Option<MenuPopupInstantReason>>,
    pub surface: MenuSurfaceRuntime,
}

/// Thin DOM wrapper over [`monoxus_core::menubar::MenubarRuntimeContext`].
#[derive(Clone)]
pub struct DomMenubarRuntimeContext {
    core: CoreMenubarRuntimeContext,
    pub state: Signal<MenubarState>,
}

pub type MenubarRuntimeContext = DomMenubarRuntimeContext;

impl Deref for DomMenubarRuntimeContext {
    type Target = CoreMenubarRuntimeContext;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DomMenubarRuntimeContext {
    pub fn new(
        relationships: MenubarRelationships,
        value_state: ControllableSignal<String>,
        dir: Direction,
        loop_focus: bool,
        submenu_open_delay_ms: Option<u64>,
    ) -> Self {
        let root_id = relationships.root_id().to_owned();
        let core = CoreMenubarRuntimeContext::new_with_host(
            relationships,
            root_id,
            value_state,
            dir,
            loop_focus,
            submenu_open_delay_ms,
            dom_host(),
            false,
        );
        let state = core.state;
        Self { core, state }
    }

    pub fn register_menu(&self, entry: MenubarMenuEntry, menu_handles: MenubarMenuHandles) {
        self.core.register_menu(
            entry,
            CoreMenubarMenuHandles {
                value: menu_handles.value,
                skip_exit_animation: menu_handles.skip_exit_animation,
                ignore_close_auto_focus: menu_handles.ignore_close_auto_focus,
                open_focus_target: menu_handles.open_focus_target,
                instant_reason: menu_handles.instant_reason,
                surface: Some(menu_handles.surface.core_surface().clone()),
            },
        );
    }
}
