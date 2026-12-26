//! Host-neutral shared [`MenubarRuntimeContext`] orchestration over [`HostHandle`] and
//! [`RovingFocusRuntime`].

use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};
use ui_sdk::menu::{MenuKey, MenuOpenFocusTarget, MenuPopupInstantReason};
use ui_sdk::menubar::{
    MenubarCrossMenuResult, MenubarMenuEntry, MenubarNavigationStep, MenubarRelationships,
    MenubarState,
};

use crate::{
    foundation::{
        keyboard::is_ime_composing_key,
        roving_focus::{RovingFocusConfig, RovingFocusRuntime, use_roving_focus_group_with_host},
        shared::{Direction, Orientation},
        state::{ChangeOutcome, ControllableSignal, sync_signal},
    },
    host::{FocusRequest, HostHandle},
    menu::{MenuSurfaceRuntime, translate_menu_key},
};

/// Per-menu metadata shared between a menubar-bridged `MenuRoot` and its `MenuTrigger`.
#[derive(Clone)]
pub struct MenubarSingleMenuContext {
    pub value: String,
    pub trigger_id: Signal<String>,
    pub content_id: Signal<String>,
    pub disabled: Signal<bool>,
}

/// Registered per-menu runtime handles coordinated by [`MenubarRuntimeContext`].
#[derive(Clone)]
pub struct MenubarMenuHandles {
    pub value: String,
    pub skip_exit_animation: Signal<bool>,
    pub ignore_close_auto_focus: Signal<bool>,
    pub open_focus_target: Signal<MenuOpenFocusTarget>,
    pub instant_reason: Signal<Option<MenuPopupInstantReason>>,
    pub surface: Option<MenuSurfaceRuntime>,
}

/// Shared coordinator runtime for `Menubar.Root`, child `Menubar.Menu`s, and `Menubar.Trigger`s
/// (`MB-1`..`MB-7`).
#[derive(Clone)]
pub struct MenubarRuntimeContext {
    host: HostHandle,
    focus_trigger_on_hover_switch: bool,
    pub relationships: MenubarRelationships,
    pub root_id: Signal<String>,
    pub roving: RovingFocusRuntime,
    pub value_state: ControllableSignal<String>,
    pub state: Signal<MenubarState>,
    pub handles: Signal<Vec<MenubarMenuHandles>>,
    pub submenu_open_delay_ms: Signal<Option<u64>>,
    pub dismiss_on_window_blur: Signal<bool>,
}

impl MenubarRuntimeContext {
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_host(
        relationships: MenubarRelationships,
        root_dom_id: String,
        value_state: ControllableSignal<String>,
        dir: Direction,
        loop_focus: bool,
        submenu_open_delay_ms: Option<u64>,
        host: HostHandle,
        focus_trigger_on_hover_switch: bool,
    ) -> Self {
        let effective_root_id = if root_dom_id.is_empty() {
            relationships.root_id().to_owned()
        } else {
            root_dom_id
        };
        let initial_active = value_state.try_peek_cloned().filter(|v| !v.is_empty());
        let roving = use_roving_focus_group_with_host(
            RovingFocusConfig::new()
                .with_orientation(Orientation::Horizontal)
                .with_direction(dir)
                .with_loop_focus(loop_focus),
            initial_active.clone(),
            effective_root_id.clone(),
            host,
        );
        let initial_state = MenubarState::new(relationships.clone())
            .with_active_value(initial_active)
            .with_direction(dir)
            .with_loop_focus(loop_focus);
        let mut root_id_sig = use_signal(|| effective_root_id.clone());
        sync_signal(&mut root_id_sig, effective_root_id);
        let mut delay_sig = use_signal(|| submenu_open_delay_ms);
        sync_signal(&mut delay_sig, submenu_open_delay_ms);
        Self {
            host,
            focus_trigger_on_hover_switch,
            relationships,
            root_id: root_id_sig,
            roving,
            value_state,
            state: use_signal(|| initial_state),
            handles: use_signal(Vec::new),
            submenu_open_delay_ms: delay_sig,
            dismiss_on_window_blur: use_signal(|| false),
        }
    }

    pub const fn host(&self) -> HostHandle {
        self.host
    }

    pub fn current_root_id(&self) -> String {
        self.root_id
            .try_peek()
            .ok()
            .map(|g| g.clone())
            .filter(|id| !id.is_empty())
            .unwrap_or_else(|| self.relationships.root_id().to_owned())
    }

    pub fn set_root_id(&self, id: String) {
        let mut sig = self.root_id;
        sync_signal(&mut sig, id.clone());
        self.roving.set_root_dom_id(id);
    }

    pub fn active_value(&self) -> Option<String> {
        self.state
            .try_read()
            .ok()
            .and_then(|s| s.active_value().map(str::to_owned))
    }

    pub fn is_menu_open(&self, value: &str) -> bool {
        self.active_value().as_deref() == Some(value)
    }

    pub fn all_trigger_ids(&self) -> Vec<String> {
        self.state
            .try_read()
            .map(|s| s.menus().iter().map(|m| m.trigger_id.clone()).collect())
            .unwrap_or_default()
    }

    pub fn register_menu(&self, entry: MenubarMenuEntry, menu_handles: MenubarMenuHandles) {
        {
            let mut st = self.state;
            if let Ok(mut w) = st.try_write() {
                w.register_menu(entry);
            }
        }
        {
            let mut hs = self.handles;
            if let Ok(mut w) = hs.try_write() {
                w.retain(|h| h.value != menu_handles.value);
                w.push(menu_handles);
            }
        }
        self.sync_dom_order();
    }

    pub fn unregister_menu(&self, value: &str) {
        {
            let mut st = self.state;
            if let Ok(mut w) = st.try_write() {
                w.unregister_menu(value);
            }
        }
        {
            let mut hs = self.handles;
            if let Ok(mut w) = hs.try_write() {
                w.retain(|h| h.value != value);
            }
        }
    }

    pub fn sync_dom_order(&self) {
        self.roving.sync_dom_order();
        let live_root_id = self.current_root_id();
        let trigger_ids: Vec<String> = self
            .state
            .try_peek()
            .map(|s| s.menus().iter().map(|m| m.trigger_id.clone()).collect())
            .unwrap_or_default();
        if trigger_ids.len() <= 1 || live_root_id.is_empty() {
            return;
        }
        let trigger_refs: Vec<&str> = trigger_ids.iter().map(String::as_str).collect();
        if let Some(ordered) = self
            .host
            .focus()
            .query_descendant_order(&live_root_id, &trigger_refs)
        {
            let needs_update = self.state.try_peek().is_ok_and(|s| {
                s.menus().iter().enumerate().any(|(idx, m)| {
                    let next_pos = ordered
                        .iter()
                        .position(|id| id == &m.trigger_id)
                        .unwrap_or(m.dom_order);
                    next_pos != m.dom_order
                        || (idx > 0 && s.menus()[idx - 1].dom_order > next_pos)
                })
            });
            if !needs_update {
                return;
            }
            let mut st = self.state;
            if let Ok(mut w) = st.try_write() {
                w.sync_dom_order(&ordered);
            }
        }
    }

    pub fn sync_controlled_value(&self, controlled: Option<&str>) {
        let next = controlled.filter(|v| !v.is_empty()).map(str::to_owned);
        let prev = self.active_value();
        if prev == next {
            return;
        }
        match (prev.as_deref(), next.as_deref()) {
            (Some(prev_val), Some(next_val)) if prev_val != next_val => {
                self.mark_fast_swap_cleanup(prev_val);
                self.clear_all_instant_reasons();
                self.set_menu_instant_reason(next_val, Some(MenuPopupInstantReason::Group));
            }
            _ => {
                self.clear_all_instant_reasons();
            }
        }
        if let Some(ref target) = next {
            self.roving.set_current_tab_stop(Some(target.clone()));
            let mut st = self.state;
            let _ = st.try_write().map(|mut w| w.open_menu(target));
        } else {
            let mut st = self.state;
            let _ = st.try_write().map(|mut w| w.close_all());
        }
    }

    fn clear_all_instant_reasons(&self) {
        if let Ok(hs) = self.handles.try_peek() {
            for h in hs.iter() {
                let mut ir = h.instant_reason;
                let _ = ir.try_write().map(|mut w| {
                    if w.is_some() {
                        *w = None;
                    }
                });
            }
        }
    }

    fn set_menu_instant_reason(&self, value: &str, reason: Option<MenuPopupInstantReason>) {
        if let Ok(hs) = self.handles.try_peek()
            && let Some(h) = hs.iter().find(|h| h.value == value)
        {
            let mut ir = h.instant_reason;
            let _ = ir.try_write().map(|mut w| {
                if *w != reason {
                    *w = reason;
                }
            });
        }
    }

    fn mark_fast_swap_cleanup(&self, previous_value: &str) {
        if let Ok(hs) = self.handles.try_peek()
            && let Some(h) = hs.iter().find(|h| h.value == previous_value)
        {
            let mut skip = h.skip_exit_animation;
            let _ = skip.try_write().map(|mut w| *w = true);
            let mut ig = h.ignore_close_auto_focus;
            let _ = ig.try_write().map(|mut w| *w = true);
        }
    }

    fn set_menu_open_focus_target(&self, value: &str, target: MenuOpenFocusTarget) {
        if let Ok(hs) = self.handles.try_peek()
            && let Some(h) = hs.iter().find(|h| h.value == value)
        {
            let mut tgt = h.open_focus_target;
            let _ = tgt.try_write().map(|mut w| *w = target);
        }
    }

    fn mark_menu_trigger_open(&self, value: &str) {
        if let Ok(hs) = self.handles.try_peek()
            && let Some(h) = hs.iter().find(|h| h.value == value)
            && let Some(ref surface) = h.surface
            && let Ok(Some(fs)) = surface.focus_scope.try_read().map(|g| *g)
        {
            fs.mark_trigger_open();
        }
    }

    pub fn record_trigger_pointer_down(&self, value: &str, x: f64, y: f64) {
        if let Ok(hs) = self.handles.try_peek()
            && let Some(h) = hs.iter().find(|h| h.value == value)
            && let Some(ref surface) = h.surface
        {
            surface.record_opened_by_pointer_down(x, y);
        }
    }

    pub fn clear_trigger_pointer_down(&self, value: &str) {
        if let Ok(hs) = self.handles.try_peek()
            && let Some(h) = hs.iter().find(|h| h.value == value)
            && let Some(ref surface) = h.surface
        {
            surface.clear_opened_by_pointer_down();
        }
    }

    pub fn open_menu(&self, value: &str, focus_target: MenuOpenFocusTarget) {
        let _ = self.open_menu_with_context(
            value,
            focus_target,
            ChangeContext::new(ChangeReason::Activation, ChangeSource::Mouse),
        );
    }

    pub fn open_menu_with_context(
        &self,
        value: &str,
        focus_target: MenuOpenFocusTarget,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let prev = self.active_value();
        let already_open = prev.as_deref() == Some(value);
        let outcome = if already_open {
            ChangeOutcome::Unchanged
        } else {
            self.value_state.set_with_context(value.to_owned(), ctx)
        };
        if outcome.is_canceled() {
            return outcome;
        }
        if matches!(
            ctx.source,
            ChangeSource::Mouse
                | ChangeSource::Touch
                | ChangeSource::Pen
                | ChangeSource::Keyboard
                | ChangeSource::Virtual
        ) {
            self.mark_menu_trigger_open(value);
        }
        self.set_menu_open_focus_target(value, focus_target);
        if let Some(prev_val) = prev.as_deref()
            && prev_val != value
        {
            self.mark_fast_swap_cleanup(prev_val);
            self.clear_all_instant_reasons();
            self.set_menu_instant_reason(value, Some(MenuPopupInstantReason::Group));
        } else if prev.is_none() {
            self.clear_all_instant_reasons();
        }
        self.roving.set_current_tab_stop(Some(value.to_owned()));
        if outcome.is_committed() {
            let mut st = self.state;
            let _ = st.try_write().map(|mut w| w.open_menu(value));
        } else if self.value_state.is_controlled() {
            let mut st = self.state;
            let _ = st
                .try_write()
                .map(|mut w| w.set_current_tabstop_value(Some(value.to_owned())));
        }
        if already_open
            && matches!(
                focus_target,
                MenuOpenFocusTarget::FirstItem | MenuOpenFocusTarget::LastItem
            )
            && let Ok(hs) = self.handles.try_peek()
            && let Some(h) = hs.iter().find(|h| h.value == value)
            && let Some(ref surface) = h.surface
        {
            surface.focus_edge_item(focus_target, true);
        }
        outcome
    }

    pub fn close_menu(&self, value: &str) {
        if self.active_value().as_deref() == Some(value) {
            self.close_all();
        }
    }

    pub fn close_all(&self) {
        let _ = self.close_all_with_context(ChangeContext::new(
            ChangeReason::Activation,
            ChangeSource::Mouse,
        ));
    }

    pub fn close_all_with_context(&self, ctx: ChangeContext) -> ChangeOutcome {
        let outcome = self.value_state.set_with_context(String::new(), ctx);
        if outcome.is_committed() {
            self.clear_all_instant_reasons();
            let mut st = self.state;
            let _ = st.try_write().map(|mut w| w.close_all());
        }
        outcome
    }

    /// Hover-switch (`MB-3`, `FM-MB-1`): switches only when a menu in the bar is already open,
    /// skipping exit animation of the previous menu.
    pub fn on_trigger_pointer_enter(&self, value: &str) {
        let entry = self
            .state
            .try_peek()
            .ok()
            .and_then(|s| s.on_trigger_pointer_enter(value).cloned());
        if let Some(next) = entry {
            if self.focus_trigger_on_hover_switch {
                {
                    let mut st = self.state;
                    let _ = st.try_write().map(|mut w| {
                        w.set_current_tabstop_value(Some(next.value.clone()));
                        w.set_highlighted_value(Some(next.value.clone()));
                    });
                }
                self.open_menu(&next.value, MenuOpenFocusTarget::None);
                self.host.focus().focus_by_id(
                    &next.trigger_id,
                    FocusRequest::programmatic().with_prevent_scroll(false),
                );
            } else {
                self.open_menu(&next.value, MenuOpenFocusTarget::ContentContainer);
            }
        }
    }

    pub fn on_trigger_key(&self, current_value: &str, evt: &KeyboardEvent) {
        if is_ime_composing_key(evt) {
            return;
        }
        let Some(key) = translate_menu_key(&evt.key()) else {
            return;
        };
        self.sync_dom_order();
        let step = self
            .state
            .try_peek()
            .map(|s| s.on_trigger_key(current_value, key))
            .unwrap_or(MenubarNavigationStep::None);

        match step {
            MenubarNavigationStep::None => {}
            MenubarNavigationStep::FocusTrigger { value, trigger_id } => {
                evt.prevent_default();
                evt.stop_propagation();
                self.roving.set_current_tab_stop(Some(value.clone()));
                {
                    let mut st = self.state;
                    let _ = st
                        .try_write()
                        .map(|mut w| w.set_current_tabstop_value(Some(value)));
                }
                self.host.focus().focus_by_id(
                    &trigger_id,
                    FocusRequest::keyboard().with_prevent_scroll(false),
                );
            }
            MenubarNavigationStep::FocusAndOpenMenu {
                value,
                trigger_id: _,
            } => {
                evt.prevent_default();
                evt.stop_propagation();
                let _ = self.open_menu_with_context(
                    &value,
                    MenuOpenFocusTarget::FirstItem,
                    ChangeContext::new(ChangeReason::Navigation, ChangeSource::Keyboard),
                );
            }
            MenubarNavigationStep::OpenCurrentAndFocusFirst { value } => {
                evt.prevent_default();
                evt.stop_propagation();
                let _ = self.open_menu_with_context(
                    &value,
                    MenuOpenFocusTarget::FirstItem,
                    ChangeContext::new(ChangeReason::Activation, ChangeSource::Keyboard),
                );
            }
            MenubarNavigationStep::OpenCurrentAndFocusLast { value } => {
                evt.prevent_default();
                evt.stop_propagation();
                let _ = self.open_menu_with_context(
                    &value,
                    MenuOpenFocusTarget::LastItem,
                    ChangeContext::new(ChangeReason::Activation, ChangeSource::Keyboard),
                );
            }
            MenubarNavigationStep::CloseAll => {
                evt.prevent_default();
                evt.stop_propagation();
                self.close_all();
            }
        }
    }

    pub fn handle_cross_menu_arrow(
        &self,
        current_value: &str,
        key: MenuKey,
        on_sub_trigger: bool,
        in_submenu: bool,
    ) -> bool {
        self.sync_dom_order();
        let res = self
            .state
            .try_peek()
            .map(|s| s.resolve_cross_menu_arrow(current_value, key, on_sub_trigger, in_submenu))
            .unwrap_or(MenubarCrossMenuResult::None);

        match res {
            MenubarCrossMenuResult::SwitchToMenu { value, .. } => {
                let _ = self.open_menu_with_context(
                    &value,
                    MenuOpenFocusTarget::FirstItem,
                    ChangeContext::new(ChangeReason::Navigation, ChangeSource::Keyboard),
                );
                true
            }
            MenubarCrossMenuResult::None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::{
        shared::ScopeHandle,
        state::{ControllableConfig, use_controllable_signal_config},
    };
    use crate::host::NOOP_HOST;

    #[test]
    fn menubar_runtime_fast_swap_and_cross_menu_arrow() {
        let mut vdom = VirtualDom::new(|| {
            let value_state =
                use_controllable_signal_config(ControllableConfig::new(None, String::new()));
            let rel = MenubarRelationships::new(ScopeHandle::root("mb-core-test"));
            let rt = MenubarRuntimeContext::new_with_host(
                rel,
                "mb-root".to_owned(),
                value_state,
                Direction::Ltr,
                true,
                None,
                NOOP_HOST,
                false,
            );

            let skip_a = use_signal(|| false);
            let ignore_a = use_signal(|| false);
            let focus_a = use_signal(|| MenuOpenFocusTarget::ContentContainer);
            let instant_a = use_signal(|| None::<MenuPopupInstantReason>);

            let skip_b = use_signal(|| false);
            let ignore_b = use_signal(|| false);
            let focus_b = use_signal(|| MenuOpenFocusTarget::ContentContainer);
            let instant_b = use_signal(|| None::<MenuPopupInstantReason>);

            rt.register_menu(
                MenubarMenuEntry::new("file", "trig-file", "cnt-file", false, 0),
                MenubarMenuHandles {
                    value: "file".into(),
                    skip_exit_animation: skip_a,
                    ignore_close_auto_focus: ignore_a,
                    open_focus_target: focus_a,
                    instant_reason: instant_a,
                    surface: None,
                },
            );
            rt.register_menu(
                MenubarMenuEntry::new("edit", "trig-edit", "cnt-edit", false, 1),
                MenubarMenuHandles {
                    value: "edit".into(),
                    skip_exit_animation: skip_b,
                    ignore_close_auto_focus: ignore_b,
                    open_focus_target: focus_b,
                    instant_reason: instant_b,
                    surface: None,
                },
            );

            rt.open_menu("file", MenuOpenFocusTarget::FirstItem);
            assert!(rt.is_menu_open("file"));
            assert_eq!(*focus_a.read(), MenuOpenFocusTarget::FirstItem);
            assert_eq!(*instant_a.read(), None);

            // Cross-menu arrow switches to "edit" with fast-swap cleanup on "file" and Group instant on "edit".
            assert!(rt.handle_cross_menu_arrow("file", MenuKey::ArrowRight, false, false));
            assert!(rt.is_menu_open("edit"));
            assert!(*skip_a.read());
            assert!(*ignore_a.read());
            assert_eq!(*instant_b.read(), Some(MenuPopupInstantReason::Group));

            rt.close_all();
            assert_eq!(rt.active_value(), None);
            assert_eq!(*instant_b.read(), None);
            rsx! {}
        });
        vdom.rebuild_in_place();
    }
}
