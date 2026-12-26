use std::ops::Deref;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_core::{
    host::{HostGuard, HostHandle},
    menu::{
        MenuHostAdapter, MenuRootContext as CoreMenuRootContext,
        MenuSurfaceRuntime as CoreMenuSurfaceRuntime,
        lookup_detached_menu_runtime as lookup_core_detached_menu_runtime,
        register_detached_menu_runtime as register_core_detached_menu_runtime,
        unregister_detached_menu_runtime as unregister_core_detached_menu_runtime,
        use_menu_payload_from_root, use_menu_surface_lifecycle_with_host,
    },
};

pub use monoxus_core::menu::{
    ActiveCorridorSubmenu, MenuCheckboxGroupContext, MenuGroupContext, MenuIndicatorContext,
    MenuRadioGroupContext, MenubarMenuBridge,
};
use monoxus_dom_foundation::foundation::{
    browser::{
        FocusOptions, ViewportScrollAlignment, get_element_client_rect, get_element_offset_rect,
        get_element_scroll_metrics, scroll_element_into_view_nearest, spawn_root_task,
        start_window_blur_monitor, try_scroll_item_in_container_viewport, use_is_using_keyboard,
    },
    compose::MountedHandle,
    host::dom_host,
    overlay::{
        AnyMenuHandle, CancellableDelay, ModalLayerConfig, ModalLayerHandle, ModalShieldPolicy,
        PlacementAlign, PlacementSide, Point2D, PopupAutoResizeHandle,
        compute_dom_activation_direction, is_overlay_escape_consumed, is_topmost_overlay_layer,
        mark_overlay_escape_consumed, use_modal_layer, use_popup_auto_resize,
        use_trigger_switch_transition,
    },
    shared::{Direction, Orientation},
    state::{ControllableSignal, sync_signal},
};

use super::{
    relationships::MenuRelationships,
    state::menu_css_vars,
    types::{MenuOpenFocusTarget, MenuPopupInstantReason, MenuVariant},
};

const TABBABLE_SELECTOR: &str = "a[href], area[href], button:not([disabled]), input:not([disabled]):not([type=\"hidden\"]), select:not([disabled]), textarea:not([disabled]), summary, iframe, [tabindex]:not([tabindex=\"-1\"]), [contenteditable]:not([contenteditable=\"false\"])";

struct DomMenuHostAdapter;

impl MenuHostAdapter for DomMenuHostAdapter {
    fn scroll_item_into_view(&self, content_id: &str, item_id: &str) {
        scroll_menu_item_into_view(content_id, item_id);
    }

    fn is_element_connected(&self, id: &str) -> bool {
        let doc = oxidase::dom::Document::current().unwrap_or_else(oxidase::dom::document);
        doc.element_by_id(id).is_some_and(|el| el.is_connected())
    }

    fn focus_adjacent_tabbable_outside_menus(
        &self,
        _host: HostHandle,
        trigger_id: &str,
        open_menu_ids: &[String],
        forward: bool,
    ) {
        focus_adjacent_tabbable(trigger_id, open_menu_ids, forward);
    }

    fn is_overlay_escape_consumed(&self) -> bool {
        is_overlay_escape_consumed()
    }

    fn mark_overlay_escape_consumed(&self) {
        mark_overlay_escape_consumed();
    }

    fn is_topmost_overlay_layer(&self, id: &str) -> bool {
        is_topmost_overlay_layer(id)
    }

    fn compute_activation_direction(
        &self,
        _host: HostHandle,
        prev_id: &str,
        next_id: &str,
    ) -> Option<String> {
        compute_dom_activation_direction(prev_id, next_id)
    }

    fn subscribe_window_blur(&self, on_blur: Rc<dyn Fn()>) -> Option<HostGuard> {
        Some(HostGuard::new(start_window_blur_monitor(move || on_blur())))
    }
}

static DOM_MENU_HOST_ADAPTER: DomMenuHostAdapter = DomMenuHostAdapter;

pub(crate) fn register_detached_menu_runtime(
    handle: AnyMenuHandle,
    root_id: String,
    runtime: MenuRootContext,
) {
    register_core_detached_menu_runtime(dom_host().lane_id(), handle, root_id, runtime.core);
}

pub(crate) fn unregister_detached_menu_runtime(handle: &AnyMenuHandle, root_id: &str) {
    unregister_core_detached_menu_runtime(dom_host().lane_id(), handle, root_id);
}

pub(crate) fn lookup_detached_menu_runtime(handle: &AnyMenuHandle) -> Option<MenuRootContext> {
    lookup_core_detached_menu_runtime(dom_host().lane_id(), handle).map(DomMenuRootContext::from_core)
}

/// Thin DOM wrapper over [`monoxus_core::menu::MenuRootContext`].
#[derive(Clone)]
pub struct DomMenuRootContext {
    core: CoreMenuRootContext,
    pub root_surface: DomMenuSurfaceRuntime,
    pub auto_resize: CopyValue<Option<PopupAutoResizeHandle>>,
}

pub type MenuRootContext = DomMenuRootContext;

impl Deref for DomMenuRootContext {
    type Target = CoreMenuRootContext;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DomMenuRootContext {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        variant: MenuVariant,
        relationships: MenuRelationships,
        open_state: ControllableSignal<bool>,
        on_open_change_complete: Option<EventHandler<bool>>,
        modal: bool,
        dir: Direction,
        loop_focus: bool,
        submenu_open_delay_ms: Option<u64>,
        menubar_bridge: Option<MenubarMenuBridge>,
    ) -> Self {
        let using_keyboard = use_is_using_keyboard();
        let core = CoreMenuRootContext::new_with_host(
            variant,
            relationships,
            open_state,
            on_open_change_complete,
            modal,
            dir,
            loop_focus,
            submenu_open_delay_ms,
            menubar_bridge,
            using_keyboard,
            dom_host(),
            &DOM_MENU_HOST_ADAPTER,
        );
        let root_surface = DomMenuSurfaceRuntime::wrap(core.root_surface.clone());
        Self {
            core,
            root_surface,
            auto_resize: use_hook(|| CopyValue::new(None)),
        }
    }

    fn from_core(core: CoreMenuRootContext) -> Self {
        let root_surface = DomMenuSurfaceRuntime::from_core(core.root_surface.clone());
        Self {
            core,
            root_surface,
            auto_resize: CopyValue::new_in_scope(None, dioxus::core::ScopeId::ROOT),
        }
    }

    pub fn is_disabled(&self) -> bool {
        self.core.is_disabled()
    }

    pub fn css_vars(
        &self,
        placement: &monoxus_dom_foundation::foundation::overlay::FloatingPlacement,
    ) -> Vec<(String, String)> {
        menu_css_vars(placement.geometry(), self.variant)
    }

    pub fn schedule_hover_open(
        &self,
        delay_ms: u64,
        close_delay_ms: u64,
        on_open: impl FnOnce() + 'static,
    ) {
        self.core
            .schedule_hover_open_core(None, delay_ms, close_delay_ms, on_open);
    }

    pub fn schedule_hover_open_for_trigger(
        &self,
        trigger_id: Option<String>,
        delay_ms: u64,
        close_delay_ms: u64,
        on_open: impl FnOnce() + 'static,
    ) {
        self.core
            .schedule_hover_open_core(trigger_id, delay_ms, close_delay_ms, on_open);
    }

    pub fn schedule_hover_close(&self, close_delay_ms: u64, on_close: impl FnOnce() + 'static) {
        self.core.schedule_hover_close_core(close_delay_ms, on_close);
    }

    pub fn on_trigger_hover_leave(
        &self,
        trigger_id: &str,
        exit_point: Point2D,
        close_delay_ms: u64,
        on_close: impl FnOnce() + 'static,
    ) {
        self.core.on_trigger_hover_leave_core(
            trigger_id,
            Some(exit_point),
            close_delay_ms,
            on_close,
        );
    }

    pub fn on_popup_hover_leave(&self, exit_point: Point2D) {
        self.core.on_popup_hover_leave_core(Some(exit_point));
    }

    pub fn popup_size(&self) -> Option<(f32, f32)> {
        self.auto_resize
            .try_read()
            .ok()
            .and_then(|g| *g)
            .and_then(|ar| ar.committed_size())
            .map(|s| (s.width(), s.height()))
            .or_else(|| self.core.popup_size.try_read().ok().and_then(|g| *g))
    }

    pub fn popup_size_vars(&self) -> Option<String> {
        self.auto_resize
            .try_read()
            .ok()
            .and_then(|g| *g)
            .and_then(|ar| ar.popup_size_vars())
    }

    pub fn positioner_size_vars(&self) -> Option<String> {
        self.auto_resize
            .try_read()
            .ok()
            .and_then(|g| *g)
            .and_then(|ar| ar.positioner_size_vars())
    }

    pub fn popup_anchoring_style(&self, side: PlacementSide, is_rtl: bool) -> Option<&'static str> {
        let has_viewport = self.core.viewport_ids.try_read().is_ok_and(|g| g.is_some());
        self.auto_resize
            .try_read()
            .ok()
            .and_then(|g| *g)
            .and_then(|ar| ar.anchoring_style(side, is_rtl, has_viewport))
    }

    pub fn auto_resize(&self) -> Option<PopupAutoResizeHandle> {
        self.auto_resize.try_read().ok().and_then(|g| *g)
    }

    pub fn previous_popup_size(&self) -> Option<(f32, f32)> {
        self.auto_resize
            .try_read()
            .ok()
            .and_then(|g| *g)
            .and_then(|ar| ar.previous_size())
            .map(|s| (s.width(), s.height()))
            .or_else(|| self.core.previous_popup_size())
    }

    pub fn measure_popup_size(&self, popup_id: &str) {
        if let Some(ar) = self.auto_resize() {
            let pos_id = self
                .root_surface
                .positioner_id
                .try_peek()
                .ok()
                .and_then(|g| g.clone());
            let (cur_id, prev_id) = self
                .core
                .viewport_ids
                .try_peek()
                .ok()
                .and_then(|g| g.clone())
                .map(|(c, p)| (Some(c), Some(p)))
                .unwrap_or((None, None));
            let floating = self.root_surface.floating.try_read().ok().and_then(|g| *g);
            ar.measure_and_transition(
                popup_id,
                pos_id.as_deref(),
                prev_id.as_deref(),
                cur_id.as_deref(),
                floating,
            );
            return;
        }
        if let Some(rect) = get_element_offset_rect(popup_id)
            && rect.width() > 0.0
            && rect.height() > 0.0
        {
            let mut sig = self.core.popup_size;
            sync_signal(&mut sig, Some((rect.width(), rect.height())));
        }
    }

    pub fn clear_popup_size(&self) {
        if let Some(ar) = self.auto_resize() {
            ar.reset();
        }
        let mut sig = self.core.popup_size;
        sync_signal(&mut sig, None);
    }
}

/// Thin DOM wrapper over [`monoxus_core::menu::MenuSurfaceRuntime`].
#[derive(Clone)]
pub struct DomMenuSurfaceRuntime {
    core: CoreMenuSurfaceRuntime,
    pub orientation: Signal<Option<Orientation>>,
    pub highlight_item_on_hover: Signal<Option<bool>>,
    pub modal_layer: CopyValue<Option<ModalLayerHandle>>,
}

pub type MenuSurfaceRuntime = DomMenuSurfaceRuntime;

impl Deref for DomMenuSurfaceRuntime {
    type Target = CoreMenuSurfaceRuntime;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DomMenuSurfaceRuntime {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        surface_key: String,
        is_submenu: bool,
        open: Signal<bool>,
        content_id: String,
        wrapper_id: String,
        anchor_id: String,
        default_side: PlacementSide,
        default_align: PlacementAlign,
        default_side_offset: f32,
        default_align_offset: f32,
        loop_focus: bool,
    ) -> Self {
        let core = CoreMenuSurfaceRuntime::new_with_host(
            surface_key,
            is_submenu,
            open,
            content_id,
            wrapper_id,
            anchor_id,
            default_side,
            default_align,
            default_side_offset,
            default_align_offset,
            loop_focus,
            dom_host(),
            &DOM_MENU_HOST_ADAPTER,
        );
        Self::wrap(core)
    }

    fn wrap(core: CoreMenuSurfaceRuntime) -> Self {
        Self {
            core,
            orientation: use_signal(|| None),
            highlight_item_on_hover: use_signal(|| None),
            modal_layer: use_hook(|| CopyValue::new(None)),
        }
    }

    fn from_core(core: CoreMenuSurfaceRuntime) -> Self {
        Self {
            core,
            orientation: Signal::new_in_scope(None, dioxus::core::ScopeId::ROOT),
            highlight_item_on_hover: Signal::new_in_scope(None, dioxus::core::ScopeId::ROOT),
            modal_layer: CopyValue::new_in_scope(None, dioxus::core::ScopeId::ROOT),
        }
    }

    pub fn is_pointer_leaving_away_from_submenu(
        side: PlacementSide,
        delta_x: f64,
        from_content_to_trigger: bool,
    ) -> bool {
        CoreMenuSurfaceRuntime::is_pointer_leaving_away_from_submenu(
            side,
            delta_x,
            from_content_to_trigger,
        )
    }

    pub fn capture_content_mount(&self, handle: MountedHandle) {
        self.core.capture_content_mount_core(handle, None);
    }

    pub(crate) fn core_surface(&self) -> &CoreMenuSurfaceRuntime {
        &self.core
    }

    pub fn stop_monitors(&self) {
        if let Some(m) = self.modal_layer.try_read().ok().and_then(|h| *h) {
            m.release();
        }
        self.core.stop_monitors();
    }
}

pub type MenuSurfaceContext = monoxus_core::menu::MenuSurfaceContext<MenuSurfaceRuntime>;

/// Reads the typed payload from the enclosing `MenuRoot`'s attached `MenuHandle`.
pub fn use_menu_payload<P: Clone + 'static>() -> Option<P> {
    let root = try_consume_context::<MenuRootContext>()?;
    use_menu_payload_from_root(&root.core)
}

/// Submenu state provided by `MenuSub` to `SubTrigger`, `Portal`, `SubContent`, and `SubContentStatic`.
#[derive(Clone)]
pub struct MenuSubContext {
    pub sub_id: String,
    pub trigger_id: String,
    pub content_id: String,
    pub wrapper_id: String,
    pub open_state: ControllableSignal<bool>,
    pub open: Signal<bool>,
    pub open_delay_ms: u64,
    pub parent_surface: MenuSurfaceRuntime,
    pub surface: MenuSurfaceRuntime,
    pub hover_delay: CancellableDelay,
    pub opened_by_pointer_move: Signal<bool>,
}

impl MenuSubContext {
    pub fn is_open(&self) -> bool {
        self.open.try_read().map(|g| *g).unwrap_or(false)
    }

    pub fn cancel_hover_timer(&self) {
        self.hover_delay.cancel();
    }

    pub fn request_open(&self, next: bool, focus_target: MenuOpenFocusTarget) {
        self.cancel_hover_timer();
        {
            let mut tgt = self.surface.open_focus_target;
            let _ = tgt.try_write().map(|mut w| *w = focus_target);
        }
        if next {
            let close_ctx = self.clone();
            self.parent_surface.activate_child_submenu(
                &self.sub_id,
                &self.surface.core,
                &self.content_id,
                Rc::new(move || {
                    close_ctx.request_open(false, MenuOpenFocusTarget::None);
                }),
            );
        } else {
            self.parent_surface.deactivate_child_submenu(
                &self.sub_id,
                &self.surface.core,
                &self.content_id,
            );
        }
        self.open_state.set(next);
    }

    pub fn close_and_focus_trigger(&self, focus_trigger: bool, using_keyboard: bool) {
        self.request_open(false, MenuOpenFocusTarget::None);
        if focus_trigger {
            let trigger_id = self
                .surface
                .anchor_id
                .try_peek()
                .ok()
                .map(|g| g.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| self.trigger_id.clone());
            self.parent_surface
                .highlight_item(Some(trigger_id), true, using_keyboard);
        }
    }
}

/// Provide core lifecycle hooks plus DOM-specific auto-resize, trigger-switch transition, and
/// `ModalLayerHandle` scroll lock / inert shielding.
pub fn use_menu_surface_lifecycle(surface: MenuSurfaceRuntime, root: MenuRootContext) {
    use_menu_surface_lifecycle_with_host(surface.core.clone(), root.core.clone(), None);

    let is_open = (surface.open)();
    let content_id = surface.current_content_id();
    let wrapper_id = surface.current_wrapper_id();
    let portal_id_opt = surface.portal_id.read().clone();
    let should_render = surface.should_render_content();
    let registered_positioner_id = surface
        .positioner_id
        .read()
        .clone()
        .filter(|id| !id.is_empty());

    // DOM popup auto-resize & trigger-switch instant transitions
    let active_tid = if !surface.is_submenu {
        root.resolved_anchor_id()
    } else {
        String::new()
    };
    let current_content_key = root.content_key();
    let (vp_current_id, vp_previous_id) = if !surface.is_submenu {
        root.viewport_ids
            .read()
            .clone()
            .map(|(c, p)| (Some(c), Some(p)))
            .unwrap_or((None, None))
    } else {
        (None, None)
    };
    let floating = surface.floating.try_read().ok().and_then(|g| *g);
    let auto_resize = use_popup_auto_resize(
        !surface.is_submenu && is_open,
        !surface.is_submenu && should_render && !surface.is_presence_hidden(),
        current_content_key,
        content_id.clone(),
        registered_positioner_id.clone(),
        vp_previous_id,
        vp_current_id,
        floating,
    );
    if !surface.is_submenu {
        let mut ar_slot = root.auto_resize;
        ar_slot.set(Some(auto_resize));
    }
    {
        let ir_clear = root.instant_reason;
        let ir_restore = root.instant_reason;
        let pos_for_switch = registered_positioner_id
            .clone()
            .unwrap_or_else(|| content_id.clone());
        use_trigger_switch_transition(
            !surface.is_submenu && is_open,
            active_tid,
            pos_for_switch,
            Rc::new(move || {
                let mut sig = ir_clear;
                if sig
                    .try_peek()
                    .is_ok_and(|v| *v != Some(MenuPopupInstantReason::Dismiss))
                {
                    sync_signal(&mut sig, None);
                }
            }),
            Rc::new(move || {
                let mut sig = ir_restore;
                sync_signal(&mut sig, Some(MenuPopupInstantReason::TriggerChange));
            }),
        );
    }

    // DOM Modal shielding + scroll lock
    let is_modal = root.is_modal();
    let prevent_scroll = *surface.prevent_scroll.read();
    let subcontents = surface.child_subcontents.read().clone();
    let branches = surface.branches.read().clone();
    let mut modal_keep_ids = vec![content_id, wrapper_id];
    if let Some(ref pid) = registered_positioner_id
        && !modal_keep_ids.contains(pid)
    {
        modal_keep_ids.push(pid.clone());
    }
    if let Some(ref pid) = portal_id_opt
        && !modal_keep_ids.contains(pid)
    {
        modal_keep_ids.push(pid.clone());
    }
    for cid in &subcontents {
        if !modal_keep_ids.contains(cid) {
            modal_keep_ids.push(cid.clone());
        }
    }
    for bid in &branches {
        if !modal_keep_ids.contains(bid) {
            modal_keep_ids.push(bid.clone());
        }
    }
    let trigger_id = root.trigger_id.read().clone();
    match root.variant {
        MenuVariant::Menu => {
            if !trigger_id.is_empty() && !modal_keep_ids.contains(&trigger_id) {
                modal_keep_ids.push(trigger_id);
            }
            if !is_modal {
                for tid in root.registered_trigger_ids.read().iter() {
                    if !modal_keep_ids.contains(tid) {
                        modal_keep_ids.push(tid.clone());
                    }
                }
                if let Some(ref handle) = *root.handle.read() {
                    for tid in handle.registered_trigger_ids() {
                        if !modal_keep_ids.contains(&tid) {
                            modal_keep_ids.push(tid);
                        }
                    }
                }
            }
        }
        MenuVariant::Menubar => {
            if let Some(bridge) = root.menubar_bridge.as_ref() {
                if !bridge.menubar_root_id.is_empty()
                    && !modal_keep_ids.contains(&bridge.menubar_root_id)
                {
                    modal_keep_ids.push(bridge.menubar_root_id.clone());
                }
                for tid in (bridge.all_trigger_ids)() {
                    if !modal_keep_ids.contains(&tid) {
                        modal_keep_ids.push(tid);
                    }
                }
            }
        }
        MenuVariant::ContextMenu => {}
    }

    let modal_active = !surface.is_submenu && is_open && (is_modal || prevent_scroll);
    let shield_policy = if !is_modal {
        ModalShieldPolicy::None
    } else if root.variant == MenuVariant::ContextMenu {
        ModalShieldPolicy::AriaHiddenOnly
    } else {
        ModalShieldPolicy::InertAndAriaHidden
    };
    let modal_cfg = ModalLayerConfig {
        lock_id: surface.surface_key.clone(),
        keep_ids: modal_keep_ids,
        shield_policy,
        prevent_scroll: is_modal || prevent_scroll,
        prevent_body_pointer_events: is_modal
            && !matches!(root.variant, MenuVariant::ContextMenu | MenuVariant::Menubar),
        restore_delay: None,
    };
    let modal_handle = use_modal_layer(modal_active, modal_cfg);
    let mut modal_slot = surface.modal_layer;
    modal_slot.set(Some(modal_handle));
}

pub fn monotonic_ms() -> u64 {
    dom_host().clock().now_ms().unwrap_or(0)
}

fn try_scroll_menu_item_within_container(content_id: &str, item_id: &str) -> bool {
    if content_id.is_empty() {
        scroll_element_into_view_nearest(item_id);
        return true;
    }
    let Some(container_rect) = get_element_client_rect(content_id) else {
        return false;
    };
    let Some(item_rect) = get_element_client_rect(item_id) else {
        return false;
    };
    if item_rect.height <= 0.0 || container_rect.height <= 0.0 {
        return false;
    }

    let is_scrollable = get_element_scroll_metrics(content_id)
        .is_some_and(|m| m.client_height > 0.0 && m.scroll_height > m.client_height + 1.0);
    if !is_scrollable {
        scroll_element_into_view_nearest(item_id);
        return true;
    }

    try_scroll_item_in_container_viewport(content_id, item_id, ViewportScrollAlignment::Nearest)
}

fn scroll_menu_item_into_view(content_id: &str, item_id: &str) {
    let content_id = content_id.to_owned();
    let item_id = item_id.to_owned();
    spawn_root_task(async move {
        for attempt in 0..3 {
            if try_scroll_menu_item_within_container(&content_id, &item_id) {
                break;
            }
            if attempt < 2 {
                let _ = oxidase::frame::next_frame().await;
            }
        }
    });
}

fn focus_adjacent_tabbable(trigger_id: &str, open_menu_ids: &[String], forward: bool) {
    let Some(doc) = oxidase::dom::Document::current() else {
        return;
    };
    let Some(body) = doc.query_selector("body") else {
        return;
    };

    let open_containers: Vec<oxidase::dom::Element> = open_menu_ids
        .iter()
        .filter_map(|id| doc.element_by_id(id))
        .collect();

    let all_candidates = body.query_selector_all(TABBABLE_SELECTOR);
    let filtered: Vec<oxidase::dom::Element> = all_candidates
        .into_iter()
        .filter(|el| {
            let inside_menu = open_containers
                .iter()
                .any(|menu| menu.id() == el.id() || menu.contains(el));
            !inside_menu && !el.has_attribute("inert") && !el.has_attribute("aria-hidden")
        })
        .collect();

    if let Some(pos) = filtered
        .iter()
        .position(|el| el.id().as_deref() == Some(trigger_id))
    {
        let next = if forward {
            filtered.get(pos + 1)
        } else {
            pos.checked_sub(1).and_then(|idx| filtered.get(idx))
        };
        if let Some(target) = next {
            let _ = target
                .focus_sync_with_options(FocusOptions::with_focus_visible(false, Some(true)));
        }
        return;
    }

    if let Some(trigger_el) = doc.element_by_id(trigger_id) {
        let fallback_selector = format!("[id=\"{trigger_id}\"], {TABBABLE_SELECTOR}");
        let all_with_trigger: Vec<oxidase::dom::Element> = body
            .query_selector_all(&fallback_selector)
            .into_iter()
            .filter(|el| {
                let inside_menu = open_containers
                    .iter()
                    .any(|menu| menu.id() == el.id() || menu.contains(el));
                el.id().as_deref() == Some(trigger_id)
                    || (!inside_menu
                        && !el.has_attribute("inert")
                        && !el.has_attribute("aria-hidden"))
            })
            .collect();
        if let Some(anchor_pos) = all_with_trigger
            .iter()
            .position(|el| el.id().as_deref() == trigger_el.id().as_deref())
        {
            let target = if forward {
                all_with_trigger.get(anchor_pos + 1)
            } else {
                anchor_pos
                    .checked_sub(1)
                    .and_then(|idx| all_with_trigger.get(idx))
            };
            if let Some(el) = target {
                let _ = el
                    .focus_sync_with_options(FocusOptions::with_focus_visible(false, Some(true)));
            }
        }
    }
}
