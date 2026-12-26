// [KEEP-MONOXUS-BRAND] Re-exports `ui_sdk::menu::state` with Monoxus/Radix `menu_css_vars` and `MenuRootState` compat shims.
use ui_sdk::foundation::{
    overlay::{FloatingLayer, GeometryVars, PortalHost},
    shared::Direction,
    state::DataState,
};

pub use ui_sdk::menu::state::{
    MenuContentState, SubmenuIntentMachine, TypeaheadBuffer, checkbox_group_item_state,
    first_enabled_item_id, last_enabled_item_id, match_next_typeahead_item,
    menu_css_vars_with_prefix, resolve_menu_navigation, resolve_menu_navigation_with_options,
    toggle_checkbox_group_value,
};

use super::{
    attrs::{MenuContentAttributes, MenuRootAttributes, MenuTriggerAttributes},
    relationships::MenuRootRelationships,
    types::{MenuKey, MenuOpenFocusTarget, MenuTriggerAction, MenuVariant},
};

const MONOXUS_CSS_PREFIX: &str = "monoxus";

const fn radix_compatibility_prefix(variant: MenuVariant) -> &'static str {
    match variant {
        MenuVariant::Menu => "radix-menu",
        MenuVariant::ContextMenu => "radix-context-menu",
        MenuVariant::Menubar => "radix-menubar",
    }
}

/// Emit canonical `--monoxus-<variant>-*`, `--radix-<variant>-*`, and Base UI unprefixed CSS variables without duplicates.
pub fn menu_css_vars(geometry: &GeometryVars, variant: MenuVariant) -> Vec<(String, String)> {
    let mut vars = menu_css_vars_with_prefix(geometry, variant, MONOXUS_CSS_PREFIX);

    for (name, value) in
        geometry.compatibility_alias_iter(radix_compatibility_prefix(variant), "trigger")
    {
        if !vars.iter().any(|(existing, _)| existing == &name) {
            vars.push((name, value));
        }
    }

    for (name, value) in geometry.unprefixed_css_iter() {
        if !vars.iter().any(|(existing, _)| existing == &name) {
            vars.push((name, value));
        }
    }

    for (name, value) in geometry.unprefixed_positioner_size_entries() {
        let name = name.to_owned();
        if !vars.iter().any(|(existing, _)| existing == &name) {
            vars.push((name, value));
        }
    }

    vars
}

/// Format `--popup-width` and `--popup-height` inline CSS variables for `Menu::Popup` and `Menu::Viewport` `[data-previous]`.
pub fn menu_popup_size_css_vars(width: f32, height: f32) -> String {
    format!("--popup-width: {width}px; --popup-height: {height}px;")
}

/// Pure headless state container for a `Menu` root + trigger + content pair.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuRootState(ui_sdk::menu::state::MenuRootState);

impl From<ui_sdk::menu::state::MenuRootState> for MenuRootState {
    #[inline]
    fn from(inner: ui_sdk::menu::state::MenuRootState) -> Self {
        Self(inner)
    }
}

impl From<MenuRootState> for ui_sdk::menu::state::MenuRootState {
    #[inline]
    fn from(state: MenuRootState) -> Self {
        state.0
    }
}

impl MenuRootState {
    pub fn new(relationships: MenuRootRelationships, open: bool) -> Self {
        Self(ui_sdk::menu::state::MenuRootState::new(relationships, open))
    }

    pub fn inner(&self) -> &ui_sdk::menu::state::MenuRootState {
        &self.0
    }

    pub fn as_inner(&self) -> &ui_sdk::menu::state::MenuRootState {
        &self.0
    }

    pub fn into_inner(self) -> ui_sdk::menu::state::MenuRootState {
        self.0
    }

    pub fn with_direction(self, direction: Direction) -> Self {
        Self(self.0.with_direction(direction))
    }

    pub fn with_modal(self, modal: bool) -> Self {
        Self(self.0.with_modal(modal))
    }

    pub fn with_loop_focus(self, loop_focus: bool) -> Self {
        Self(self.0.with_loop_focus(loop_focus))
    }

    pub fn with_disabled(self, disabled: bool) -> Self {
        Self(self.0.with_disabled(disabled))
    }

    pub fn with_portal_host(self, portal_host: PortalHost) -> Self {
        Self(self.0.with_portal_host(portal_host))
    }

    pub fn with_floating(self, floating: FloatingLayer) -> Self {
        Self(self.0.with_floating(floating))
    }

    pub fn with_open_on_hover(self, open_on_hover: bool) -> Self {
        Self(self.0.with_open_on_hover(open_on_hover))
    }

    pub fn with_hover_open_delay_ms(self, delay_ms: u64) -> Self {
        Self(self.0.with_hover_open_delay_ms(delay_ms))
    }

    pub fn with_hover_close_delay_ms(self, delay_ms: u64) -> Self {
        Self(self.0.with_hover_close_delay_ms(delay_ms))
    }

    pub fn relationships(&self) -> &MenuRootRelationships {
        self.0.relationships()
    }

    pub fn content(&self) -> &MenuContentState {
        self.0.content()
    }

    pub fn content_mut(&mut self) -> &mut MenuContentState {
        self.0.content_mut()
    }

    pub fn is_open(&self) -> bool {
        self.0.is_open()
    }

    pub fn is_disabled(&self) -> bool {
        self.0.is_disabled()
    }

    pub fn is_modal(&self) -> bool {
        self.0.is_modal()
    }

    pub fn open_on_hover(&self) -> bool {
        self.0.open_on_hover()
    }

    pub fn hover_open_delay_ms(&self) -> u64 {
        self.0.hover_open_delay_ms()
    }

    pub fn hover_close_delay_ms(&self) -> u64 {
        self.0.hover_close_delay_ms()
    }

    pub fn data_state(&self) -> DataState {
        self.0.data_state()
    }

    pub fn open_focus_target(&self) -> MenuOpenFocusTarget {
        self.0.open_focus_target()
    }

    pub fn set_open_focus_target(&mut self, target: MenuOpenFocusTarget) {
        self.0.set_open_focus_target(target);
    }

    pub fn resolve_trigger_pointer_down(&self, trigger_disabled: bool) -> MenuTriggerAction {
        self.0.resolve_trigger_pointer_down(trigger_disabled)
    }

    pub fn resolve_trigger_key(&self, key: MenuKey, trigger_disabled: bool) -> MenuTriggerAction {
        self.0.resolve_trigger_key(key, trigger_disabled)
    }

    pub fn css_vars(&self, geometry: &GeometryVars) -> Vec<(String, String)> {
        menu_css_vars(geometry, MenuVariant::Menu)
    }

    pub fn css_vars_with_prefix(
        &self,
        geometry: &GeometryVars,
        prefix: &str,
    ) -> Vec<(String, String)> {
        self.0.css_vars_with_prefix(geometry, prefix)
    }

    pub fn root_attrs(&self) -> MenuRootAttributes {
        self.0.root_attrs().into()
    }

    pub fn trigger_attrs(&self, trigger_disabled: bool) -> MenuTriggerAttributes {
        self.0.trigger_attrs(trigger_disabled).into()
    }

    pub fn content_attrs(&self) -> MenuContentAttributes {
        self.0.content_attrs().into()
    }
}

#[cfg(test)]
mod tests {
    use ui_sdk::foundation::{
        overlay::{FloatingLayer, PlacementSide, Rect, Size},
        shared::ScopeHandle,
    };

    use super::*;
    use crate::compat::menu::types::{
        MENU_PARTS, MENU_RADIX_ANCHOR_LABEL, MENU_RADIX_COMPATIBILITY_PREFIX,
    };

    #[test]
    fn menu_css_vars_emits_monoxus_radix_and_unprefixed_aliases_without_duplicates() {
        for (variant, expected_radix) in [
            (MenuVariant::Menu, "radix-menu"),
            (MenuVariant::ContextMenu, "radix-context-menu"),
            (MenuVariant::Menubar, "radix-menubar"),
        ] {
            let layer = FloatingLayer::new(PlacementSide::Bottom).with_namespace(variant.as_str());
            let geometry =
                layer.geometry_vars(Rect::new(10.0, 20.0, 80.0, 30.0), Size::new(160.0, 120.0));
            let vars = menu_css_vars(&geometry, variant);

            let monoxus_prefix = format!("--monoxus-{}", variant.as_str());
            let radix_prefix = format!("--{expected_radix}");

            assert!(
                vars.iter()
                    .any(|(k, _)| k == &format!("{monoxus_prefix}-content-transform-origin"))
            );
            assert!(
                vars.iter()
                    .any(|(k, _)| k == &format!("{monoxus_prefix}-content-available-width"))
            );
            assert!(
                vars.iter()
                    .any(|(k, _)| k == &format!("{monoxus_prefix}-anchor-width"))
            );
            assert!(
                vars.iter()
                    .any(|(k, _)| k == &format!("{radix_prefix}-content-transform-origin"))
            );
            assert!(
                vars.iter()
                    .any(|(k, _)| k == &format!("{radix_prefix}-trigger-width"))
            );
            assert!(vars.iter().any(|(k, _)| k == "--available-width"));
            assert!(vars.iter().any(|(k, _)| k == "--available-height"));
            assert!(vars.iter().any(|(k, _)| k == "--anchor-width"));
            assert!(vars.iter().any(|(k, _)| k == "--anchor-height"));
            assert!(vars.iter().any(|(k, _)| k == "--transform-origin"));
            assert!(vars.iter().any(|(k, _)| k == "--positioner-width"));
            assert!(vars.iter().any(|(k, _)| k == "--positioner-height"));

            let unique_count = {
                let mut keys: Vec<&str> = vars.iter().map(|(k, _)| k.as_str()).collect();
                keys.sort_unstable();
                keys.dedup();
                keys.len()
            };
            assert_eq!(unique_count, vars.len(), "duplicate CSS var emitted");
        }
    }

    #[test]
    fn menu_root_state_compat_emits_monoxus_attrs_and_css_vars() {
        let rel = MenuRootRelationships::new(ScopeHandle::root("menu").child("m-1"));
        let state = MenuRootState::new(rel, true);

        assert_eq!(state.root_attrs().part_attr, "data-monoxus-menu-root");
        assert_eq!(
            state.trigger_attrs(false).part_attr,
            "data-monoxus-menu-trigger"
        );
        assert_eq!(state.content_attrs().part_attr, "data-monoxus-menu-content");
        assert_eq!(MENU_PARTS.len(), 30);
        assert_eq!(MENU_RADIX_COMPATIBILITY_PREFIX, "radix-menu");
        assert_eq!(MENU_RADIX_ANCHOR_LABEL, "trigger");

        let layer = FloatingLayer::new(PlacementSide::Bottom).with_namespace("menu");
        let geometry =
            layer.geometry_vars(Rect::new(0.0, 0.0, 120.0, 32.0), Size::new(180.0, 120.0));
        let vars = state.css_vars(&geometry);
        assert!(vars.iter().any(|(k, _)| k == "--monoxus-menu-anchor-width"));
        assert!(vars.iter().any(|(k, _)| k == "--radix-menu-trigger-width"));
        assert!(vars.iter().any(|(k, _)| k == "--anchor-width"));
        assert!(vars.iter().any(|(k, _)| k == "--available-height"));
        assert!(vars.iter().any(|(k, _)| k == "--transform-origin"));
    }
}
