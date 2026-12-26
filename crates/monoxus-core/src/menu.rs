//! Host-neutral shared [`MenuRootContext`], [`MenuSurfaceRuntime`], and submenu orchestration
//! over [`HostHandle`], [`OverlayHoverBridge`], [`OverlayHoverTreeContext`], and
//! [`FloatingHandle`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use ui_sdk::context_menu::VirtualAnchorPoint;
use ui_sdk::foundation::overlay::floating::{
    FloatingCollisionAvoidance, FloatingPlacement, FloatingPositionMethod, FloatingReadiness,
    PlacementAlign, PlacementSide, StickyStrategy,
};
use ui_sdk::foundation::overlay::grace::{DEFAULT_GRACE_PADDING, GraceTransit, Point2D, Rect2D};
use ui_sdk::foundation::overlay::presence::{PresenceState, TransitionStatus};
use ui_sdk::foundation::overlay::viewport::compute_activation_direction_from_centers;
use ui_sdk::foundation::typeahead::{TypeaheadBuffer, TypeaheadCandidate, TypeaheadConfig};
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use ui_sdk::menu::{
    CheckedState, MENU_CONTEXT_DEFAULT_SIDE_OFFSET, MENU_DEFAULT_SIDE_OFFSET,
    MENU_DEFAULT_SUBMENU_OPEN_DELAY_MS, MENU_PATIENT_CLICK_THRESHOLD_MS,
    MENU_SUBMENU_CORRIDOR_BUFFER_PX, MENU_SUBMENU_CORRIDOR_FALLBACK_MS,
    MENU_SUBMENU_GRACE_PADDING_PX, MENU_SUBMENU_RETURN_DISENGAGE_MS,
    MENU_SUBMENU_TRIGGER_INSET_PX, MENU_TYPEAHEAD_TIMEOUT_MS, MenuItemEntry, MenuItemKind,
    MenuKey, MenuNavigationStep, MenuOpenFocusTarget, MenuPopupInstantReason, MenuRelationships,
    MenuTriggerOwnership, MenuTriggerPressDecision, MenuVariant, PressedItemSnapshot,
    first_enabled_item_id, last_enabled_item_id, menu_css_vars, resolve_menu_navigation,
};

use crate::{
    foundation::{
        compose::MountedHandle,
        keyboard::is_ime_composing_key,
        overlay::{
            AnyMenuHandle, CancellableDelay, CloseFocusLocation, DismissBehavior, DismissCallbacks,
            DismissEvent, FloatingHandle, FloatingMonitorSpec, FloatingScrollPolicy,
            FocusReturnMode, GraceCorridorHandle, GraceCorridorOutcome, GuardSlot,
            HoverCorridorOptions, OverlayDismissConfig, OverlayDismissLayerHandle,
            OverlayFocusScopeConfig, OverlayFocusScopeHandle, OverlayHoverBridge,
            OverlayHoverTreeContext, PresenceHandle, SUBMENU_INTENT_MIN_PROGRESS_PX,
            use_cancellable_delay_with_host, use_floating_layer_with_host,
            use_grace_corridor_with_host, use_guard_slot, use_overlay_dismiss_layer_with_host,
            use_overlay_focus_scope_with_host, use_overlay_handle_version,
            use_overlay_hover_bridge_with_host, use_overlay_hover_tree_node,
            use_presence_with_keep_mounted_and_host,
        },
        shared::{
            Direction, EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent, Orientation,
            PointerDownOutsideEvent, PreventableEvent,
        },
        state::{ChangeOutcome, ControllableSignal, sync_signal},
    },
    host::{
        FloatingUpdateMode, FocusRequest, HostFocusTarget, HostGuard, HostHandle,
        OverlayFocusRequest,
    },
};

/// Select event passed to `Item`, `CheckboxItem`, `RadioItem`, and `SubTrigger` `on_select` handlers.
pub type MenuSelectEvent = PreventableEvent<()>;

/// Preventable outside-interaction event passed to `on_pointer_down_outside` / `on_focus_outside`
/// / `on_interact_outside`.
pub type MenuOutsideEvent = PreventableEvent<Option<String>>;

/// Preventable event passed to `on_escape_key_down`, `on_open_auto_focus`, and
/// `on_close_auto_focus`.
pub type MenuPreventableEvent = PreventableEvent<()>;

/// Default hover grace corridor stall timeout for hover-opened root menus (ms).
pub const MENU_HOVER_GRACE_STALL_TIMEOUT_MS: u64 = 300;

type CloseOnceCell = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

/// Translate Dioxus `keyboard_types::Key` into host-neutral [`MenuKey`].
pub fn translate_menu_key(key: &Key) -> Option<MenuKey> {
    match key {
        Key::Named(NamedKey::ArrowDown) => Some(MenuKey::ArrowDown),
        Key::Named(NamedKey::ArrowUp) => Some(MenuKey::ArrowUp),
        Key::Named(NamedKey::ArrowRight) => Some(MenuKey::ArrowRight),
        Key::Named(NamedKey::ArrowLeft) => Some(MenuKey::ArrowLeft),
        Key::Named(NamedKey::Home) => Some(MenuKey::Home),
        Key::Named(NamedKey::End) => Some(MenuKey::End),
        Key::Named(NamedKey::PageUp) => Some(MenuKey::PageUp),
        Key::Named(NamedKey::PageDown) => Some(MenuKey::PageDown),
        Key::Named(NamedKey::Enter) => Some(MenuKey::Enter),
        Key::Named(NamedKey::Escape) => Some(MenuKey::Escape),
        Key::Named(NamedKey::Tab) => Some(MenuKey::Tab),
        Key::Named(NamedKey::Backspace) => Some(MenuKey::Backspace),
        Key::Character(s) => {
            if s == " " {
                Some(MenuKey::Space)
            } else {
                let mut chars = s.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) if !c.is_control() => Some(MenuKey::Char(c)),
                    _ => None,
                }
            }
        }
        _ => None,
    }
}

thread_local! {
    static DETACHED_MENU_RUNTIMES: RefCell<Vec<(u64, AnyMenuHandle, String, MenuRootContext)>> =
        const { RefCell::new(Vec::new()) };
}

/// Registers a detached [`MenuRootContext`] scoped to `(lane_id, handle, root_id)` for FM-A2
/// dual-lane isolation.
pub fn register_detached_menu_runtime(
    lane_id: u64,
    handle: AnyMenuHandle,
    root_id: String,
    runtime: MenuRootContext,
) {
    DETACHED_MENU_RUNTIMES.with(|cell| {
        let mut entries = cell.borrow_mut();
        entries.retain(|(_, _, _, rt)| rt.is_alive());
        if let Some(entry) = entries
            .iter_mut()
            .find(|(lid, h, rid, _)| *lid == lane_id && h == &handle && rid == &root_id)
        {
            entry.3 = runtime;
        } else {
            entries.push((lane_id, handle, root_id, runtime));
        }
    });
}

/// Unregisters a detached [`MenuRootContext`] for `(lane_id, handle, root_id)`.
pub fn unregister_detached_menu_runtime(lane_id: u64, handle: &AnyMenuHandle, root_id: &str) {
    DETACHED_MENU_RUNTIMES.with(|cell| {
        let mut entries = cell.borrow_mut();
        entries.retain(|(lid, h, rid, rt)| {
            !(*lid == lane_id && h == handle && rid == root_id) && rt.is_alive()
        });
    });
}

/// Looks up the most recently registered live detached [`MenuRootContext`] for `(lane_id, handle)`.
pub fn lookup_detached_menu_runtime(
    lane_id: u64,
    handle: &AnyMenuHandle,
) -> Option<MenuRootContext> {
    DETACHED_MENU_RUNTIMES.with(|cell| {
        let entries = cell.borrow();
        entries
            .iter()
            .rev()
            .find(|(lid, h, _, rt)| *lid == lane_id && h == handle && rt.is_alive())
            .map(|(_, _, _, rt)| rt.clone())
    })
}

/// Narrow substrate adapter for host-specific menu operations.
pub trait MenuHostAdapter {
    /// Floating auto-update dispatch mode (`Pull` on DOM, `HostPush` on Canvas).
    fn floating_update_mode(&self) -> FloatingUpdateMode {
        FloatingUpdateMode::Pull
    }

    /// Whether `use_menu_surface_lifecycle_with_host` mounts a core `FloatingHandle` (`true` on
    /// DOM; `false` on GPU when `MenuPositioner` pushes host registrations directly).
    fn manage_floating_in_lifecycle(&self) -> bool {
        true
    }

    /// Whether `use_menu_surface_lifecycle_with_host` registers a root-level
    /// [`OverlayDismissLayerHandle`] (`true` on DOM; `false` on GPU when `MenuPopup` syncs host
    /// dismiss layers).
    fn register_root_dismiss_layer(&self) -> bool {
        true
    }

    /// Whether `apply_open_focus` defers its first attempt to `schedule_next_frame` (DOM waits for
    /// layout/portal commit; GPU tries synchronously first and retries on next frame if needed).
    fn defer_open_focus_to_next_frame(&self) -> bool {
        true
    }

    /// Whether `use_menu_surface_lifecycle_with_host` restores close focus via simple
    /// `apply_close_focus` (`true` on DOM) or `apply_close_focus_with_options` (`false` on GPU).
    fn restore_close_focus_via_simple_apply(&self) -> bool {
        true
    }

    /// Whether `highlight_item` requires `self.open` to be `true` before writing `highlighted_id`.
    fn require_open_to_highlight(&self) -> bool {
        false
    }

    /// Scrolls `item_id` into view within `content_id`.
    fn scroll_item_into_view(&self, _content_id: &str, _item_id: &str) {}

    /// Returns `true` when `id` is currently mounted/connected in the host tree.
    fn is_element_connected(&self, _id: &str) -> bool {
        true
    }

    /// Finds the next tabbable target ID outside `open_menu_ids` when Tab-exiting a non-modal menu.
    fn find_next_tab_target_outside_menus(
        &self,
        _open_menu_ids: &[String],
        _backwards: bool,
    ) -> Option<String> {
        None
    }

    /// Focuses the adjacent tabbable element outside `open_menu_ids` relative to `trigger_id`.
    /// Default delegates to [`find_next_tab_target_outside_menus`](Self::find_next_tab_target_outside_menus).
    fn focus_adjacent_tabbable_outside_menus(
        &self,
        host: HostHandle,
        _trigger_id: &str,
        open_menu_ids: &[String],
        forward: bool,
    ) {
        if let Some(next_id) = self.find_next_tab_target_outside_menus(open_menu_ids, !forward) {
            host.focus()
                .focus_by_id(&next_id, FocusRequest::keyboard().with_prevent_scroll(false));
        }
    }

    /// Returns `true` when another overlay already consumed the current Escape press.
    fn is_overlay_escape_consumed(&self) -> bool {
        false
    }

    /// Marks the current Escape press as consumed.
    fn mark_overlay_escape_consumed(&self) {}

    /// Returns `true` when `id` is the topmost overlay layer.
    fn is_topmost_overlay_layer(&self, _id: &str) -> bool {
        true
    }

    /// Returns `true` when the host bridge owns top-down Escape dispatch for root menus (GPU).
    fn is_host_bridge_handling_escape(&self) -> bool {
        false
    }

    /// Returns `true` when `id` is tabbable in the host tree.
    fn is_tabbable(&self, _id: &str) -> bool {
        true
    }

    /// Clears focus in the host tree (used by GPU `ContextMenu` when closing without a trigger).
    fn blur_focus(&self) {}

    /// Computes trigger-switch activation direction between `prev_id` and `next_id`.
    fn compute_activation_direction(
        &self,
        host: HostHandle,
        prev_id: &str,
        next_id: &str,
    ) -> Option<String> {
        if prev_id.is_empty() || next_id.is_empty() || prev_id == next_id {
            return None;
        }
        let prev = host.overlay_pointer().element_rect(prev_id)?;
        let next = host.overlay_pointer().element_rect(next_id)?;
        compute_activation_direction_from_centers(
            (prev.x + prev.width / 2.0) as f32,
            (prev.y + prev.height / 2.0) as f32,
            (next.x + next.width / 2.0) as f32,
            (next.y + next.height / 2.0) as f32,
        )
    }

    /// Subscribes to host window blur events for `dismiss_on_window_blur`.
    fn subscribe_window_blur(&self, _on_blur: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }

    /// Whether window blur always dismisses open root menus even when `dismiss_on_window_blur`
    /// is left at its default `false` (Canvas/GPU lane behavior).
    fn always_dismiss_on_window_blur(&self) -> bool {
        false
    }

    /// Optional hook invoked after a root menu tree closes via `close_menu_tree_with_event`.
    fn on_root_tree_closed(&self, _root: &MenuRootContext) {}

    /// Optional hook invoked when a hover-opened menu is promoted to click-owned.
    fn on_hover_promoted_to_click(&self, _root: &MenuRootContext) {}

    /// Extra open-menu IDs (e.g. host branch registrations) included in Tab-out exclusions.
    fn extra_open_menu_ids(&self, _root: &MenuRootContext) -> Vec<String> {
        Vec::new()
    }
}

/// Default no-op [`MenuHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopMenuHost;

impl MenuHostAdapter for NoopMenuHost {}

/// Shared static [`NoopMenuHost`] instance.
pub static NOOP_MENU_HOST: NoopMenuHost = NoopMenuHost;

/// Hook provided by `Menubar` when a menu instance belongs to a horizontal `Menubar` (`MB-4`, `MB-6`).
#[derive(Clone)]
pub struct MenubarMenuBridge {
    pub menubar_root_id: String,
    pub menu_value: String,
    pub all_trigger_ids: Rc<dyn Fn() -> Vec<String>>,
    pub on_cross_menu_arrow: Rc<dyn Fn(MenuKey, bool, bool) -> bool>,
    pub close_menubar: Rc<dyn Fn()>,
}

/// Active child submenu currently registered for hover grace corridor tracking (`M-11`).
#[derive(Clone)]
pub struct ActiveCorridorSubmenu {
    pub sub_id: String,
    pub trigger_id: String,
    pub content_id: String,
    pub side: PlacementSide,
    pub close_sub: Rc<dyn Fn()>,
}

/// Shared root context provided by `MenuRoot`, `ContextMenuRoot`, or `MenubarMenu`.
#[derive(Clone)]
pub struct MenuRootContext {
    host: HostHandle,
    adapter: &'static dyn MenuHostAdapter,
    pub variant: MenuVariant,
    pub relationships: MenuRelationships,
    pub open_state: ControllableSignal<bool>,
    pub open: Signal<bool>,
    pub on_open_change_complete: CopyValue<Option<EventHandler<bool>>>,
    pub modal: Signal<bool>,
    pub dismiss_on_window_blur: Signal<bool>,
    pub dir: Signal<Direction>,
    pub loop_focus: Signal<bool>,
    pub disabled: Signal<bool>,
    pub orientation: Signal<Orientation>,
    pub highlight_item_on_hover: Signal<bool>,
    pub close_parent_on_esc: Signal<Option<bool>>,
    pub on_item_highlighted: CopyValue<Option<EventHandler<Option<String>>>>,
    pub handle: Signal<Option<AnyMenuHandle>>,
    pub trigger_id: Signal<String>,
    pub active_inline_trigger_id: Signal<Option<String>>,
    pub registered_trigger_ids: Signal<Vec<String>>,
    pub previous_trigger_id: Signal<Option<String>>,
    pub anchor_id: Signal<Option<String>>,
    pub virtual_anchor: Signal<Option<(f64, f64)>>,
    pub virtual_anchor_is_touch: Signal<bool>,
    pub open_focus_target: Signal<MenuOpenFocusTarget>,
    pub ignore_close_auto_focus: Signal<bool>,
    pub last_dismiss_was_outside_pointer: CopyValue<bool>,
    pub skip_exit_animation: Signal<bool>,
    pub using_keyboard: Signal<bool>,
    pub last_pointer_type: Signal<Option<String>>,
    pub submenu_open_delay_ms: Signal<u64>,
    pub hover: OverlayHoverBridge,
    pub hover_grace: GraceCorridorHandle,
    pub hover_tree: OverlayHoverTreeContext,
    pub opened_via_hover: Signal<bool>,
    pub trigger_ownership: CopyValue<MenuTriggerOwnership>,
    pub stick_if_open_delay: CancellableDelay,
    pub alive: CopyValue<bool>,
    pub instant_reason: Signal<Option<MenuPopupInstantReason>>,
    pub activation_direction: Signal<Option<String>>,
    pub popup_size: Signal<Option<(f32, f32)>>,
    pub previous_popup_size: Signal<Option<(f32, f32)>>,
    pub viewport_transitioning: Signal<bool>,
    pub viewport_transition_delay: CancellableDelay,
    pub viewport_ids: Signal<Option<(String, String)>>,
    pub content_key: Signal<String>,
    pub root_surface: MenuSurfaceRuntime,
    pub menubar_bridge: Option<MenubarMenuBridge>,
    #[allow(clippy::type_complexity)]
    pub child_close_handlers: Signal<Vec<(String, Rc<dyn Fn()>)>>,
}

impl MenuRootContext {
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_host(
        variant: MenuVariant,
        relationships: MenuRelationships,
        open_state: ControllableSignal<bool>,
        on_open_change_complete: Option<EventHandler<bool>>,
        modal: bool,
        dir: Direction,
        loop_focus: bool,
        submenu_open_delay_ms: Option<u64>,
        menubar_bridge: Option<MenubarMenuBridge>,
        using_keyboard: Signal<bool>,
        host: HostHandle,
        adapter: &'static dyn MenuHostAdapter,
    ) -> Self {
        let open = open_state.signal();
        let default_side = match variant {
            MenuVariant::ContextMenu => PlacementSide::Right,
            _ => PlacementSide::Bottom,
        };
        let default_side_offset = match variant {
            MenuVariant::ContextMenu => MENU_CONTEXT_DEFAULT_SIDE_OFFSET,
            _ => MENU_DEFAULT_SIDE_OFFSET,
        };
        let root_surface = MenuSurfaceRuntime::new_with_host(
            relationships.root_id().to_owned(),
            false,
            open,
            relationships.content_id().to_owned(),
            relationships.wrapper_id().to_owned(),
            relationships.trigger_id().to_owned(),
            default_side,
            PlacementAlign::Start,
            default_side_offset,
            0.0,
            loop_focus,
            host,
            adapter,
        );

        let mut on_open_change_complete_slot =
            use_hook(|| CopyValue::new(on_open_change_complete));
        on_open_change_complete_slot.set(on_open_change_complete);
        let on_item_highlighted =
            use_hook(|| CopyValue::new(Option::<EventHandler<Option<String>>>::None));

        let hover_tree = use_overlay_hover_tree_node(relationships.root_id().to_owned());
        let hover = use_overlay_hover_bridge_with_host(host, Some(hover_tree.clone()));
        let hover_grace = hover.grace();
        let opened_via_hover = use_signal(|| false);
        let trigger_ownership = use_hook(|| CopyValue::new(MenuTriggerOwnership::new()));
        let stick_if_open_delay = use_cancellable_delay_with_host(host);
        let viewport_transition_delay = use_cancellable_delay_with_host(host);
        let mut alive = use_hook(|| CopyValue::new(true));
        use_drop(move || {
            if let Ok(mut flag) = alive.try_write() {
                *flag = false;
            }
            hover.cancel_all();
            stick_if_open_delay.cancel();
            viewport_transition_delay.cancel();
        });

        let resolved_delay = submenu_open_delay_ms.unwrap_or(MENU_DEFAULT_SUBMENU_OPEN_DELAY_MS);
        let mut delay_sig = use_signal(|| resolved_delay);
        sync_signal(&mut delay_sig, resolved_delay);

        Self {
            host,
            adapter,
            variant,
            relationships: relationships.clone(),
            open_state,
            open,
            on_open_change_complete: on_open_change_complete_slot,
            modal: use_signal(|| modal),
            dismiss_on_window_blur: use_signal(|| false),
            dir: use_signal(|| dir),
            loop_focus: use_signal(|| loop_focus),
            disabled: use_signal(|| false),
            orientation: use_signal(|| Orientation::Vertical),
            highlight_item_on_hover: use_signal(|| true),
            close_parent_on_esc: use_signal(|| None),
            on_item_highlighted,
            handle: use_signal(|| None),
            trigger_id: use_signal(|| relationships.trigger_id().to_owned()),
            active_inline_trigger_id: use_signal(|| None),
            registered_trigger_ids: use_signal(Vec::new),
            previous_trigger_id: use_signal(|| None),
            anchor_id: use_signal(|| None),
            virtual_anchor: use_signal(|| None),
            virtual_anchor_is_touch: use_signal(|| false),
            open_focus_target: use_signal(|| MenuOpenFocusTarget::ContentContainer),
            ignore_close_auto_focus: use_signal(|| false),
            last_dismiss_was_outside_pointer: use_hook(|| CopyValue::new(false)),
            skip_exit_animation: use_signal(|| false),
            using_keyboard,
            last_pointer_type: use_signal(|| None),
            submenu_open_delay_ms: delay_sig,
            hover,
            hover_grace,
            hover_tree,
            opened_via_hover,
            trigger_ownership,
            stick_if_open_delay,
            alive,
            instant_reason: use_signal(|| None),
            activation_direction: use_signal(|| None),
            popup_size: use_signal(|| None),
            previous_popup_size: use_signal(|| None),
            viewport_transitioning: use_signal(|| false),
            viewport_transition_delay,
            viewport_ids: use_signal(|| None),
            content_key: use_signal(String::new),
            root_surface,
            menubar_bridge,
            child_close_handlers: use_signal(Vec::new),
        }
    }

    pub const fn host(&self) -> HostHandle {
        self.host
    }

    pub const fn adapter(&self) -> &'static dyn MenuHostAdapter {
        self.adapter
    }

    pub fn is_open(&self) -> bool {
        self.open.try_read().map(|g| *g).unwrap_or(false)
    }

    pub fn is_modal(&self) -> bool {
        self.modal.try_read().map(|g| *g).unwrap_or(true) && !self.is_opened_via_hover()
    }

    pub fn is_raw_modal(&self) -> bool {
        self.modal.try_read().map(|g| *g).unwrap_or(true)
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled.try_read().map(|g| *g).unwrap_or(false)
    }

    pub fn orientation(&self) -> Orientation {
        self.orientation
            .try_read()
            .map(|g| *g)
            .unwrap_or(Orientation::Vertical)
    }

    pub fn highlight_item_on_hover(&self) -> bool {
        self.highlight_item_on_hover
            .try_read()
            .map(|g| *g)
            .unwrap_or(true)
    }

    pub fn effective_close_parent_on_esc(&self, default_value: bool) -> bool {
        self.close_parent_on_esc
            .try_read()
            .ok()
            .and_then(|g| *g)
            .unwrap_or(default_value)
    }

    pub fn direction(&self) -> Direction {
        self.dir.try_read().map(|g| *g).unwrap_or(Direction::Ltr)
    }

    pub fn is_alive(&self) -> bool {
        self.alive.try_read().is_ok_and(|g| *g)
    }

    pub fn is_opened_via_hover(&self) -> bool {
        self.opened_via_hover
            .try_read()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn set_opened_via_hover(&self, via_hover: bool) {
        let mut sig = self.opened_via_hover;
        sync_signal(&mut sig, via_hover);
        self.hover.set_opened_via_hover(via_hover);
    }

    pub fn has_open_child_menu(&self) -> bool {
        self.hover_tree.has_open_hover_child()
            || self
                .root_surface
                .active_submenu_id
                .try_peek()
                .is_ok_and(|g| g.is_some())
            || !self
                .root_surface
                .child_subcontents
                .try_peek()
                .map(|v| v.is_empty())
                .unwrap_or(true)
    }

    pub fn should_suppress_hover_leave(&self) -> bool {
        !self.is_opened_via_hover()
            || self
                .trigger_ownership
                .try_read()
                .is_ok_and(|o| o.should_suppress_hover_leave())
    }

    pub fn cancel_hover_timers(&self) {
        self.hover.cancel_all();
    }

    pub fn stop_hover_corridor(&self) {
        self.hover.grace().clear();
    }

    pub fn clear_stick_if_open(&self) {
        let mut own = self.trigger_ownership;
        if let Ok(mut w) = own.try_write() {
            w.clear_stick_if_open();
        }
    }

    fn effective_trigger_count(&self) -> usize {
        let inline_count = self
            .registered_trigger_ids
            .try_peek()
            .map(|list| list.len())
            .unwrap_or(0);
        let handle_count = self
            .handle
            .try_peek()
            .ok()
            .and_then(|h| h.as_ref().map(|handle| handle.registered_trigger_ids().len()))
            .unwrap_or(0);
        inline_count.max(handle_count).max(1)
    }

    pub fn record_hover_open(&self, trigger_id: Option<&str>) {
        let now_ms = self.host.clock().now_ms();
        let trigger_count = self.effective_trigger_count();
        let mut own = self.trigger_ownership;
        if let Ok(mut w) = own.try_write() {
            w.set_trigger_count(trigger_count);
            if let Some(now) = now_ms {
                w.record_hover_open(trigger_id, now);
            } else {
                w.record_open_change(true, trigger_id, true);
            }
        }
        self.hover.record_hover_open(MENU_PATIENT_CLICK_THRESHOLD_MS);
        self.set_opened_via_hover(true);
        let rt = self.clone();
        self.stick_if_open_delay
            .schedule(MENU_PATIENT_CLICK_THRESHOLD_MS, move || {
                rt.clear_stick_if_open();
            });
    }

    pub fn record_click_open(&self, trigger_id: Option<&str>) {
        let trigger_count = self.effective_trigger_count();
        let mut own = self.trigger_ownership;
        if let Ok(mut w) = own.try_write() {
            w.set_trigger_count(trigger_count);
            w.record_open_change(true, trigger_id, false);
        }
        self.hover.record_click_open();
        self.set_opened_via_hover(false);
        self.stick_if_open_delay.cancel();
    }

    pub fn record_close_ownership(&self) {
        let mut own = self.trigger_ownership;
        if let Ok(mut w) = own.try_write() {
            w.record_open_change(false, None, false);
        }
        self.hover.record_close();
        self.set_opened_via_hover(false);
        self.stick_if_open_delay.cancel();
    }

    pub fn clear_hover_ownership(&self) {
        self.record_close_ownership();
    }

    pub fn resolve_trigger_press(
        &self,
        trigger_id: &str,
        toggle: bool,
    ) -> MenuTriggerPressDecision {
        let open = self.is_open();
        let now = self.host.clock().now_ms();
        let opened_by_click = !self.is_opened_via_hover();
        let trigger_count = self.effective_trigger_count();
        let mut own = self.trigger_ownership;
        let decision = own
            .try_write()
            .map(|mut w| {
                w.set_trigger_count(trigger_count);
                w.resolve_trigger_press(open, trigger_id, toggle, opened_by_click, now)
            })
            .unwrap_or(MenuTriggerPressDecision::Close);
        if decision.promoted_to_click() {
            self.hover.record_click_open();
            self.set_opened_via_hover(false);
            self.stick_if_open_delay.cancel();
            self.adapter.on_hover_promoted_to_click(self);
        }
        decision
    }

    pub fn should_stick_and_promote_on_trigger_press(&self, trigger_id: &str) -> bool {
        if !self.is_open() || !self.is_opened_via_hover() {
            return false;
        }
        self.resolve_trigger_press(trigger_id, true)
            == MenuTriggerPressDecision::StickAndPromoteToClick
    }

    /// Reconciled hover-open scheduling supporting inline multi-trigger switching (`Drift 3`)
    /// and detached `AnyMenuHandle` trigger switching on both DOM and GPU lanes.
    pub fn schedule_hover_open_core(
        &self,
        trigger_id: Option<String>,
        delay_ms: u64,
        close_delay_ms: u64,
        on_open: impl FnOnce() + 'static,
    ) {
        self.hover.set_close_delay_ms(close_delay_ms);
        if self.is_disabled() {
            return;
        }
        if self.is_open() {
            let same_trigger = trigger_id.as_deref().is_none_or(|tid| {
                self.is_opened_by_inline_trigger(tid)
                    || self
                        .handle
                        .try_peek()
                        .ok()
                        .and_then(|h| h.as_ref().map(|handle| handle.is_opened_by_trigger(tid)))
                        .unwrap_or(false)
            });
            if same_trigger || !self.is_opened_via_hover() {
                return;
            }
        }
        let rt = self.clone();
        self.hover
            .schedule_open(delay_ms, close_delay_ms, false, move || {
                if rt.is_disabled() || (rt.is_open() && !rt.is_opened_via_hover()) {
                    return;
                }
                rt.record_hover_open(trigger_id.as_deref());
                on_open();
            });
    }

    /// Reconciled hover-close scheduling (`Drift 1`): when `close_delay_ms == 0`, defers 1 frame
    /// via `host.clock().schedule_next_frame` on BOTH DOM and GPU lanes so trigger -> popup enter
    /// always cancels close cleanly.
    pub fn schedule_hover_close_core(&self, close_delay_ms: u64, on_close: impl FnOnce() + 'static) {
        self.hover.set_close_delay_ms(close_delay_ms);
        if !self.is_opened_via_hover() {
            return;
        }
        let rt_veto = self.clone();
        self.hover.on_trigger_leave(
            "",
            "",
            Point2D::new(0.0, 0.0),
            &[],
            HoverCorridorOptions::default(),
            close_delay_ms,
            move || rt_veto.has_open_child_menu(),
            on_close,
        );
    }

    /// Reconciled trigger hover-leave (`Drift 1` + `Drift 2`): unified `GraceTransit` flags
    /// (`require_intent = true`, `stall_timeout = Some(MENU_HOVER_GRACE_STALL_TIMEOUT_MS)`),
    /// `has_open_child_menu()` veto, and 1-frame 0ms close deferral on BOTH DOM and GPU lanes.
    pub fn on_trigger_hover_leave_core(
        &self,
        trigger_id: &str,
        exit_point: Option<Point2D>,
        close_delay_ms: u64,
        on_close: impl FnOnce() + 'static,
    ) {
        self.hover.set_close_delay_ms(close_delay_ms);
        if !self.is_open() || self.should_suppress_hover_leave() {
            self.hover.cancel_all();
            return;
        }
        let Some(point) = exit_point else {
            self.schedule_hover_close_core(close_delay_ms, on_close);
            return;
        };
        let popup_id = self.root_surface.current_content_id();
        if let (Some(trigger_rect), Some(popup_rect)) = (
            self.host.overlay_pointer().element_rect(trigger_id),
            self.host.overlay_pointer().element_rect(&popup_id),
        ) {
            let transit = GraceTransit::new(
                point,
                trigger_rect,
                popup_rect,
                Some(DEFAULT_GRACE_PADDING),
                true,
            );
            let close_slot: CloseOnceCell =
                Rc::new(RefCell::new(Some(Box::new(on_close))));
            let rt_veto = self.clone();
            let rt = self.clone();
            let _ = self.hover.grace().start_with_exit_point_and_veto(
                point,
                transit,
                Some(MENU_HOVER_GRACE_STALL_TIMEOUT_MS),
                move || rt_veto.has_open_child_menu(),
                move |outcome| match outcome {
                    GraceCorridorOutcome::InTransit(_)
                    | GraceCorridorOutcome::ReachedTarget(_) => {}
                    GraceCorridorOutcome::ExitedCorridor(_) | GraceCorridorOutcome::Stalled => {
                        if rt.is_open()
                            && !rt.should_suppress_hover_leave()
                            && !rt.has_open_child_menu()
                            && let Some(close_fn) = close_slot.borrow_mut().take()
                        {
                            if close_delay_ms == 0 {
                                close_fn();
                            } else {
                                rt.schedule_hover_close_core(close_delay_ms, close_fn);
                            }
                        }
                    }
                },
            );
            return;
        }

        self.schedule_hover_close_core(close_delay_ms, on_close);
    }

    pub fn on_popup_hover_enter(&self) {
        self.hover.on_popup_enter();
    }

    /// Reconciled popup hover-leave (`Drift 1` + `Drift 2`): unified `GraceTransit` flags
    /// (`has_landed = true`, `require_intent = true`, `stall_timeout = Some(300)`),
    /// `has_open_child_menu()` veto, and 1-frame 0ms close deferral on BOTH DOM and GPU lanes.
    pub fn on_popup_hover_leave_core(&self, exit_point: Option<Point2D>) {
        if !self.is_open() || self.should_suppress_hover_leave() {
            return;
        }
        let close_delay_ms = self.hover.close_delay_ms();
        let rt_close = self.clone();
        let perform_close = move || {
            if !rt_close.is_open() || rt_close.should_suppress_hover_leave() {
                return;
            }
            let mut ig = rt_close.ignore_close_auto_focus;
            let _ = ig.try_write().map(|mut w| *w = true);
            let outcome = rt_close.request_open_change_with_context(
                false,
                ChangeContext::new(ChangeReason::Close, ChangeSource::Mouse),
            );
            if outcome.is_accepted() {
                rt_close.close_submenus();
                rt_close.adapter.on_root_tree_closed(&rt_close);
            } else {
                let _ = ig.try_write().map(|mut w| *w = false);
            }
        };

        let Some(point) = exit_point else {
            self.schedule_hover_close_core(close_delay_ms, perform_close);
            return;
        };

        let trigger_id = self.resolved_anchor_id();
        let popup_id = self.root_surface.current_content_id();
        if let (Some(trigger_rect), Some(popup_rect)) = (
            self.host.overlay_pointer().element_rect(&trigger_id),
            self.host.overlay_pointer().element_rect(&popup_id),
        ) {
            let transit = GraceTransit::new(
                point,
                trigger_rect,
                popup_rect,
                Some(DEFAULT_GRACE_PADDING),
                true,
            )
            .with_has_landed(true);
            let close_slot: CloseOnceCell =
                Rc::new(RefCell::new(Some(Box::new(perform_close))));
            let rt_veto = self.clone();
            let rt = self.clone();
            let _ = self.hover.grace().start_with_exit_point_and_veto(
                point,
                transit,
                Some(MENU_HOVER_GRACE_STALL_TIMEOUT_MS),
                move || rt_veto.has_open_child_menu(),
                move |outcome| match outcome {
                    GraceCorridorOutcome::InTransit(_)
                    | GraceCorridorOutcome::ReachedTarget(_) => {}
                    GraceCorridorOutcome::ExitedCorridor(_) | GraceCorridorOutcome::Stalled => {
                        if rt.is_open()
                            && !rt.should_suppress_hover_leave()
                            && !rt.has_open_child_menu()
                            && let Some(close_fn) = close_slot.borrow_mut().take()
                        {
                            if close_delay_ms == 0 {
                                close_fn();
                            } else {
                                rt.schedule_hover_close_core(close_delay_ms, close_fn);
                            }
                        }
                    }
                },
            );
            return;
        }

        self.schedule_hover_close_core(close_delay_ms, perform_close);
    }

    pub fn register_inline_trigger(&self, id: &str) {
        if id.is_empty() {
            return;
        }
        let mut list = self.registered_trigger_ids;
        let already = list
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == id));
        if !already
            && let Ok(mut w) = list.try_write()
        {
            w.push(id.to_owned());
        }
        let mut tid = self.trigger_id;
        let default_tid = self.relationships.trigger_id();
        if tid
            .try_peek()
            .is_ok_and(|cur| cur.is_empty() || cur.as_str() == default_tid)
        {
            sync_signal(&mut tid, id.to_owned());
        }
    }

    pub fn unregister_inline_trigger(&self, id: &str) {
        let mut list = self.registered_trigger_ids;
        if list
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == id))
            && let Ok(mut w) = list.try_write()
        {
            w.retain(|existing| existing != id);
        }
    }

    pub fn activate_inline_trigger(&self, id: &str) {
        if id.is_empty() {
            return;
        }
        let mut active = self.active_inline_trigger_id;
        sync_signal(&mut active, Some(id.to_owned()));
        let mut tid = self.trigger_id;
        sync_signal(&mut tid, id.to_owned());
    }

    pub fn is_opened_by_inline_trigger(&self, id: &str) -> bool {
        if !self.is_open() {
            return false;
        }
        let active = self
            .active_inline_trigger_id
            .try_read()
            .ok()
            .and_then(|g| g.clone());
        if let Some(ref active_id) = active {
            return active_id == id;
        }
        self.trigger_id.try_read().is_ok_and(|g| g.as_str() == id)
    }

    pub fn resolved_instant_reason(&self) -> Option<MenuPopupInstantReason> {
        let is_open = self.is_open();
        self.instant_reason
            .try_read()
            .ok()
            .and_then(|g| *g)
            .and_then(|reason| reason.resolve_for_open(is_open))
    }

    pub fn data_instant(&self) -> Option<&'static str> {
        self.resolved_instant_reason()
            .map(MenuPopupInstantReason::as_str)
    }

    pub fn set_instant_reason(&self, reason: Option<MenuPopupInstantReason>) {
        let mut sig = self.instant_reason;
        sync_signal(&mut sig, reason);
    }

    pub fn content_key(&self) -> String {
        self.content_key
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn register_viewport_ids(&self, current_id: String, previous_id: String) {
        let mut sig = self.viewport_ids;
        sync_signal(&mut sig, Some((current_id, previous_id)));
    }

    pub fn unregister_viewport_ids(&self) {
        let mut sig = self.viewport_ids;
        sync_signal(&mut sig, None);
    }

    pub fn set_viewport_transitioning(&self, transitioning: bool) {
        let mut sig = self.viewport_transitioning;
        sync_signal(&mut sig, transitioning);
    }

    pub fn activation_direction(&self) -> Option<String> {
        self.activation_direction
            .try_read()
            .ok()
            .and_then(|g| g.clone())
    }

    pub fn is_viewport_transitioning(&self) -> bool {
        self.viewport_transitioning
            .try_read()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn previous_popup_size(&self) -> Option<(f32, f32)> {
        self.previous_popup_size.try_read().ok().and_then(|g| *g)
    }

    pub fn notify_trigger_switch(&self, next_trigger_id: &str) {
        let prev = self
            .previous_trigger_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone());
        if self.is_open() {
            if let Some(ref prev_id) = prev
                && prev_id != next_trigger_id
            {
                let dir =
                    self.adapter
                        .compute_activation_direction(self.host, prev_id, next_trigger_id);
                let mut dir_sig = self.activation_direction;
                sync_signal(&mut dir_sig, dir);
                let mut prev_tid_sig = self.previous_trigger_id;
                sync_signal(&mut prev_tid_sig, Some(next_trigger_id.to_owned()));
            } else if prev.is_none() {
                let mut prev_tid_sig = self.previous_trigger_id;
                sync_signal(&mut prev_tid_sig, Some(next_trigger_id.to_owned()));
            }
        } else if prev.is_some() {
            let mut prev_tid_sig = self.previous_trigger_id;
            sync_signal(&mut prev_tid_sig, None);
        }
    }

    pub fn resolved_anchor_id(&self) -> String {
        self.anchor_id
            .try_read()
            .ok()
            .and_then(|a| a.clone())
            .or_else(|| {
                self.handle
                    .try_read()
                    .ok()
                    .and_then(|h| h.as_ref().and_then(|handle| handle.active_trigger_id()))
            })
            .or_else(|| {
                self.active_inline_trigger_id
                    .try_read()
                    .ok()
                    .and_then(|a| a.clone())
            })
            .unwrap_or_else(|| {
                self.trigger_id
                    .try_read()
                    .map(|g| g.clone())
                    .unwrap_or_else(|_| self.relationships.trigger_id().to_owned())
            })
    }

    pub fn mark_trigger_open(&self) {
        if let Ok(Some(fs)) = self.root_surface.focus_scope.try_read().map(|g| *g) {
            fs.mark_trigger_open();
        }
    }

    pub fn request_open_change(&self, next: bool) {
        let _ = self.request_open_change_with_context(
            next,
            ChangeContext::new(ChangeReason::Activation, ChangeSource::Mouse),
        );
    }

    pub fn request_open_change_with_context(
        &self,
        next: bool,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let outcome = self.open_state.set_with_context(next, ctx);
        if !next && outcome.is_accepted() {
            self.record_close_ownership();
        }
        outcome
    }

    pub fn request_open_change_with_event(
        &self,
        next: bool,
        event: &ChangeEvent<bool>,
    ) -> ChangeOutcome {
        let outcome = self.open_state.set_with_event(next, event);
        if !next && outcome.is_accepted() {
            self.record_close_ownership();
        }
        outcome
    }

    pub fn notify_open_trigger_switch_with_context(&self, ctx: ChangeContext) -> ChangeOutcome {
        self.open_state.set_by_with_context(true, ctx, |_, _| false)
    }

    pub fn close_submenus(&self) {
        let handlers = self
            .child_close_handlers
            .try_peek()
            .map(|list| list.clone())
            .unwrap_or_default();
        for (_, close_fn) in handlers {
            close_fn();
        }
    }

    pub fn close_menu_tree(&self, focus_trigger: bool) {
        let event = ChangeEvent::new(
            false,
            ChangeContext::new(ChangeReason::Activation, ChangeSource::Mouse),
        );
        let _ = self.close_menu_tree_with_event(focus_trigger, &event);
    }

    pub fn close_menu_tree_with_event(
        &self,
        focus_trigger: bool,
        event: &ChangeEvent<bool>,
    ) -> ChangeOutcome {
        let mut ignore = self.ignore_close_auto_focus;
        if let Ok(mut w) = ignore.try_write() {
            *w = !focus_trigger;
        }
        let outcome = self.request_open_change_with_event(false, event);
        if outcome.is_accepted() {
            self.close_submenus();
            self.adapter.on_root_tree_closed(self);
        }
        outcome
    }

    pub fn register_sub_close_handler(&self, id: String, close_fn: Rc<dyn Fn()>) {
        let mut sig = self.child_close_handlers;
        if let Ok(mut list) = sig.try_write() {
            list.retain(|(existing, _)| existing != &id);
            list.push((id, close_fn));
        }
    }

    pub fn unregister_sub_close_handler(&self, id: &str) {
        let mut sig = self.child_close_handlers;
        if let Ok(mut list) = sig.try_write() {
            list.retain(|(existing, _)| existing != id);
        }
    }

    pub fn focus_root_trigger(&self) {
        let target = self
            .trigger_id
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.relationships.trigger_id().to_owned());
        if target.is_empty() || !self.adapter.is_tabbable(&target) {
            return;
        }
        let focus_visible = self.using_keyboard.try_peek().map(|g| *g).unwrap_or(false);
        let req = if focus_visible {
            FocusRequest::keyboard()
        } else {
            FocusRequest::programmatic()
        }
        .with_prevent_scroll(false);
        let _ = self.host.overlay_focus().restore_focus_target(
            &HostFocusTarget::Id(target),
            OverlayFocusRequest::new(req).with_focus_visible(Some(focus_visible)),
        );
    }

    pub fn css_vars(&self, placement: &FloatingPlacement) -> Vec<(String, String)> {
        menu_css_vars(placement.geometry(), self.variant)
    }
}

/// Shared surface runtime owning item roving registry, typeahead, positioning, dismiss, and grace
/// corridors.
#[derive(Clone)]
pub struct MenuSurfaceRuntime {
    host: HostHandle,
    adapter: &'static dyn MenuHostAdapter,
    pub surface_key: String,
    pub is_submenu: bool,
    pub open: Signal<bool>,
    pub content_id: Signal<String>,
    pub wrapper_id: Signal<String>,
    pub positioner_id: Signal<Option<String>>,
    pub portal_id: Signal<Option<String>>,
    pub arrow_id: Signal<Option<String>>,
    pub arrow_dimensions: Signal<(f32, f32)>,
    pub anchor_id: Signal<String>,
    pub is_static_surface: Signal<bool>,
    pub items: Signal<Vec<MenuItemEntry>>,
    pub highlighted_id: Signal<Option<String>>,
    pub pressed_item: Signal<Option<PressedItemSnapshot>>,
    pub pointer_up_consumed_click: Signal<Option<String>>,
    /// Timestamp (`now_ms`) and `(client_x, client_y)` origin recorded when opened via trigger
    /// `pointerdown`.
    pub opened_by_pointer_down: Signal<Option<(u64, f64, f64)>>,
    pub typeahead: Signal<TypeaheadBuffer>,
    pub typeahead_delay: CancellableDelay,
    pub active_submenu_id: Signal<Option<String>>,
    #[allow(clippy::type_complexity)]
    pub active_submenu_close: Signal<Option<(String, Rc<dyn Fn()>)>>,
    pub active_submenu_surface: Signal<Option<MenuSurfaceRuntime>>,
    pub active_corridor_sub: Signal<Option<ActiveCorridorSubmenu>>,
    pub child_subcontents: Signal<Vec<String>>,
    pub branches: Signal<Vec<String>>,
    #[allow(clippy::type_complexity)]
    pub registered_sub_triggers: Signal<Vec<(String, Rc<dyn Fn()>, Rc<dyn Fn()>)>>,
    pub on_close_submenu: Signal<Option<Rc<dyn Fn()>>>,
    pub grace_corridor: GraceCorridorHandle,
    pub last_pointer: CopyValue<Option<Point2D>>,
    pub presence: CopyValue<Option<PresenceHandle>>,
    pub floating: CopyValue<Option<FloatingHandle>>,
    pub dismiss: CopyValue<Option<OverlayDismissLayerHandle>>,
    pub focus_scope: CopyValue<Option<OverlayFocusScopeHandle>>,
    pub content_handle: Signal<Option<MountedHandle>>,
    pub open_focus_target: Signal<MenuOpenFocusTarget>,
    pub open_focus_gen: Rc<Cell<u64>>,
    pub open_focus_delay: CancellableDelay,
    pub pending_open_focus: Rc<Cell<bool>>,
    pub side: Signal<PlacementSide>,
    pub align: Signal<PlacementAlign>,
    pub side_offset: Signal<f32>,
    pub align_offset: Signal<f32>,
    pub avoid_collisions: Signal<bool>,
    pub collision_boundary: Signal<Option<String>>,
    pub collision_padding: Signal<f32>,
    pub collision_avoidance: Signal<Option<FloatingCollisionAvoidance>>,
    pub arrow_padding: Signal<f32>,
    pub sticky: Signal<StickyStrategy>,
    pub hide_when_detached: Signal<bool>,
    pub force_mount: Signal<bool>,
    pub keep_mounted: Signal<bool>,
    pub custom_anchor: Signal<Option<String>>,
    pub position_method: Signal<Option<FloatingPositionMethod>>,
    pub disable_anchor_tracking: Signal<bool>,
    pub adaptive_origin: Signal<bool>,
    pub include_arrow_height_in_offset: Signal<Option<bool>>,
    pub close_parent_on_esc: Signal<bool>,
    pub disabled: Signal<bool>,
    pub final_focus_target_id: Signal<Option<String>>,
    pub on_item_highlighted: CopyValue<Option<EventHandler<Option<String>>>>,
    pub escape_key_down_behavior: Signal<DismissBehavior>,
    pub interact_outside_behavior: Signal<DismissBehavior>,
    pub prevent_scroll: Signal<bool>,
    pub loop_focus: Signal<bool>,
    pub focus_on_open_armed: Signal<bool>,
    pub on_escape_key_down: CopyValue<Option<EventHandler<MenuPreventableEvent>>>,
    pub on_pointer_down_outside: CopyValue<Option<EventHandler<MenuOutsideEvent>>>,
    pub on_focus_outside: CopyValue<Option<EventHandler<MenuOutsideEvent>>>,
    pub on_interact_outside: CopyValue<Option<EventHandler<MenuOutsideEvent>>>,
    pub on_open_auto_focus: CopyValue<Option<EventHandler<MenuPreventableEvent>>>,
    pub on_close_auto_focus: CopyValue<Option<EventHandler<MenuPreventableEvent>>>,
}

impl MenuSurfaceRuntime {
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_host(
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
        host: HostHandle,
        adapter: &'static dyn MenuHostAdapter,
    ) -> Self {
        let initial_open = open.try_peek().map(|g| *g).unwrap_or(false);
        let grace_corridor = use_grace_corridor_with_host(host);
        let typeahead_delay = use_cancellable_delay_with_host(host);
        let open_focus_delay = use_cancellable_delay_with_host(host);

        Self {
            host,
            adapter,
            surface_key,
            is_submenu,
            open,
            content_id: use_signal(|| content_id),
            wrapper_id: use_signal(|| wrapper_id),
            positioner_id: use_signal(|| None),
            portal_id: use_signal(|| None),
            arrow_id: use_signal(|| None),
            arrow_dimensions: use_signal(|| (10.0, 5.0)),
            anchor_id: use_signal(|| anchor_id),
            is_static_surface: use_signal(|| false),
            items: use_signal(Vec::new),
            highlighted_id: use_signal(|| None),
            pressed_item: use_signal(|| None),
            pointer_up_consumed_click: use_signal(|| None),
            opened_by_pointer_down: use_signal(|| None),
            typeahead: use_signal(|| TypeaheadBuffer::new(TypeaheadConfig::MENU)),
            typeahead_delay,
            active_submenu_id: use_signal(|| None),
            active_submenu_close: use_signal(|| None),
            active_submenu_surface: use_signal(|| None),
            active_corridor_sub: use_signal(|| None),
            child_subcontents: use_signal(Vec::new),
            branches: use_signal(Vec::new),
            registered_sub_triggers: use_signal(Vec::new),
            on_close_submenu: use_signal(|| None),
            grace_corridor,
            last_pointer: use_hook(|| CopyValue::new(None)),
            presence: use_hook(|| CopyValue::new(None)),
            floating: use_hook(|| CopyValue::new(None)),
            dismiss: use_hook(|| CopyValue::new(None)),
            focus_scope: use_hook(|| CopyValue::new(None)),
            content_handle: use_signal(|| None),
            open_focus_target: use_signal(|| MenuOpenFocusTarget::ContentContainer),
            open_focus_gen: use_hook(|| Rc::new(Cell::new(0))),
            open_focus_delay,
            pending_open_focus: use_hook(|| Rc::new(Cell::new(initial_open))),
            side: use_signal(|| default_side),
            align: use_signal(|| default_align),
            side_offset: use_signal(|| default_side_offset),
            align_offset: use_signal(|| default_align_offset),
            avoid_collisions: use_signal(|| true),
            collision_boundary: use_signal(|| None),
            collision_padding: use_signal(|| 0.0),
            collision_avoidance: use_signal(|| None),
            arrow_padding: use_signal(|| 0.0),
            sticky: use_signal(|| StickyStrategy::Partial),
            hide_when_detached: use_signal(|| false),
            force_mount: use_signal(|| false),
            keep_mounted: use_signal(|| false),
            custom_anchor: use_signal(|| None),
            position_method: use_signal(|| None),
            disable_anchor_tracking: use_signal(|| false),
            adaptive_origin: use_signal(|| false),
            include_arrow_height_in_offset: use_signal(|| None),
            close_parent_on_esc: use_signal(|| true),
            disabled: use_signal(|| false),
            final_focus_target_id: use_signal(|| None),
            on_item_highlighted: use_hook(|| CopyValue::new(None)),
            escape_key_down_behavior: use_signal(|| DismissBehavior::Close),
            interact_outside_behavior: use_signal(|| DismissBehavior::Close),
            prevent_scroll: use_signal(|| false),
            loop_focus: use_signal(|| loop_focus),
            focus_on_open_armed: use_signal(|| false),
            on_escape_key_down: use_hook(|| CopyValue::new(None)),
            on_pointer_down_outside: use_hook(|| CopyValue::new(None)),
            on_focus_outside: use_hook(|| CopyValue::new(None)),
            on_interact_outside: use_hook(|| CopyValue::new(None)),
            on_open_auto_focus: use_hook(|| CopyValue::new(None)),
            on_close_auto_focus: use_hook(|| CopyValue::new(None)),
        }
    }

    pub const fn host(&self) -> HostHandle {
        self.host
    }

    pub const fn adapter(&self) -> &'static dyn MenuHostAdapter {
        self.adapter
    }

    pub fn is_open(&self) -> bool {
        self.open.try_read().map(|g| *g).unwrap_or(false)
    }

    pub fn is_exiting(&self) -> bool {
        matches!(self.presence_state(), PresenceState::Suspended)
    }

    pub fn should_render_content(&self) -> bool {
        let force = self.force_mount.try_read().map(|g| *g).unwrap_or(false);
        let keep = self.keep_mounted.try_read().map(|g| *g).unwrap_or(false);
        let is_open = self.open.try_read().map(|g| *g).unwrap_or(false);
        let present = self
            .presence
            .try_read()
            .ok()
            .and_then(|h| *h)
            .is_some_and(|h| h.should_render());
        force || keep || is_open || present
    }

    pub fn data_starting_style(&self) -> Option<&'static str> {
        self.presence
            .try_read()
            .ok()
            .and_then(|h| *h)
            .and_then(|h| h.data_starting_style())
    }

    pub fn data_ending_style(&self) -> Option<&'static str> {
        self.presence
            .try_read()
            .ok()
            .and_then(|h| *h)
            .and_then(|h| h.data_ending_style())
    }

    pub fn transition_status(&self) -> TransitionStatus {
        self.presence
            .try_read()
            .ok()
            .and_then(|h| *h)
            .map(|h| h.transition_status())
            .unwrap_or_default()
    }

    pub fn is_presence_hidden(&self) -> bool {
        let force = self.force_mount.try_read().map(|g| *g).unwrap_or(false);
        if force {
            return false;
        }
        self.presence
            .try_read()
            .ok()
            .and_then(|h| *h)
            .is_some_and(|h| h.is_hidden())
    }

    pub fn presence_state(&self) -> PresenceState {
        self.presence
            .try_read()
            .ok()
            .and_then(|h| *h)
            .map(|h| h.state())
            .unwrap_or_else(|| {
                if self.open.try_peek().map(|g| *g).unwrap_or(false) {
                    PresenceState::Mounted
                } else {
                    PresenceState::Unmounted
                }
            })
    }

    pub fn placement(&self) -> Option<FloatingPlacement> {
        self.floating
            .try_read()
            .ok()
            .and_then(|h| *h)
            .and_then(|h| h.placement())
    }

    pub fn resolved_side(&self) -> PlacementSide {
        self.placement().map(|p| p.side()).unwrap_or_else(|| {
            self.side
                .try_peek()
                .map(|g| *g)
                .unwrap_or(PlacementSide::Right)
        })
    }

    pub fn readiness(&self) -> FloatingReadiness {
        self.floating
            .try_read()
            .ok()
            .and_then(|h| *h)
            .map(|h| h.readiness())
            .unwrap_or_default()
    }

    pub fn content_z_index(&self) -> Option<String> {
        self.floating
            .try_read()
            .ok()
            .and_then(|h| *h)
            .and_then(|h| h.content_z_index())
    }

    pub fn effective_position_method(&self, root: &MenuRootContext) -> FloatingPositionMethod {
        let has_custom_anchor = self
            .custom_anchor
            .try_read()
            .ok()
            .and_then(|g| g.clone())
            .is_some_and(|id| !id.is_empty());
        let has_virtual_anchor = !self.is_submenu
            && !has_custom_anchor
            && root.variant == MenuVariant::ContextMenu
            && root
                .virtual_anchor
                .try_read()
                .ok()
                .is_some_and(|g| g.is_some());
        if has_virtual_anchor {
            FloatingPositionMethod::Fixed
        } else {
            self.position_method
                .try_read()
                .ok()
                .and_then(|g| *g)
                .unwrap_or_else(|| self.host.overlay_floating().default_position_method())
        }
    }

    pub fn register_arrow_id(&self, arrow_id: &str) {
        let mut aid = self.arrow_id;
        sync_signal(&mut aid, Some(arrow_id.to_owned()));
        if let Some(f) = self.floating.try_read().ok().and_then(|h| *h) {
            f.register_arrow_id(arrow_id);
        }
    }

    pub fn unregister_arrow_id(&self, arrow_id: &str) {
        let mut aid = self.arrow_id;
        if aid.try_peek().is_ok_and(|g| g.as_deref() == Some(arrow_id))
            && let Ok(mut w) = aid.try_write()
        {
            *w = None;
        }
        if let Some(f) = self.floating.try_read().ok().and_then(|h| *h) {
            f.unregister_arrow_id(arrow_id);
        }
    }

    pub fn set_arrow_dimensions(&self, width: f32, height: f32) {
        let mut dims = self.arrow_dimensions;
        if dims.try_peek().is_ok_and(|cur| *cur != (width, height))
            && let Ok(mut w) = dims.try_write()
        {
            *w = (width, height);
        }
    }

    pub fn capture_content_mount_core(&self, handle: MountedHandle, root: Option<&MenuRootContext>) {
        let mut sig = self.content_handle;
        if let Ok(mut w) = sig.try_write() {
            *w = Some(handle.clone());
        }
        if let Some(f) = self.floating.try_read().ok().and_then(|h| *h) {
            f.capture_content(handle);
        }
        if let Some(root) = root
            && self.pending_open_focus.get()
            && self.is_open()
        {
            self.apply_open_focus(root);
        }
    }

    pub fn current_content_id(&self) -> String {
        self.content_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn current_wrapper_id(&self) -> String {
        self.wrapper_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn current_highlighted_id(&self) -> Option<String> {
        self.highlighted_id.try_read().ok().and_then(|g| g.clone())
    }

    pub fn record_pointer(&self, x: f64, y: f64) {
        let mut lp = self.last_pointer;
        if let Ok(mut w) = lp.try_write() {
            *w = Some(Point2D::new(x, y));
        }
    }

    pub fn record_opened_by_pointer_down(&self, x: f64, y: f64) {
        let ts = self.host.clock().now_ms().unwrap_or(0);
        let mut sig = self.opened_by_pointer_down;
        if let Ok(mut w) = sig.try_write() {
            *w = Some((ts, x, y));
        }
    }

    pub fn clear_opened_by_pointer_down(&self) {
        let mut sig = self.opened_by_pointer_down;
        if sig.try_peek().is_ok_and(|g| g.is_some())
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn register_item(&self, entry: MenuItemEntry) {
        let already_exact = self
            .items
            .try_peek()
            .is_ok_and(|items| items.contains(&entry));
        if already_exact {
            return;
        }
        let mut items_sig = self.items;
        if let Ok(mut items) = items_sig.try_write() {
            if let Some(existing) = items.iter_mut().find(|e| e.id == entry.id) {
                *existing = entry;
            } else {
                items.push(entry);
            }
        }
        self.sync_items_dom_order();
    }

    pub fn unregister_item(&self, id: &str) {
        let present = self
            .items
            .try_peek()
            .is_ok_and(|items| items.iter().any(|e| e.id == id));
        if present {
            let mut items_sig = self.items;
            if let Ok(mut items) = items_sig.try_write() {
                items.retain(|e| e.id != id);
            }
        }
        if self.current_highlighted_id().as_deref() == Some(id) {
            let mut hl = self.highlighted_id;
            if let Ok(mut w) = hl.try_write() {
                *w = None;
            }
        }
    }

    pub fn sync_items_dom_order(&self) {
        let content_id = self
            .content_id
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        if content_id.is_empty() {
            return;
        }
        let ids: Vec<String> = self
            .items
            .try_peek()
            .map(|items| items.iter().map(|i| i.id.clone()).collect())
            .unwrap_or_default();
        if ids.len() <= 1 {
            return;
        }
        let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        if let Some(ordered) = self
            .host
            .focus()
            .query_descendant_order(&content_id, &id_refs)
        {
            let order_changed = self.items.try_peek().is_ok_and(|items| {
                items.iter().enumerate().any(|(idx, item)| {
                    let next_pos = ordered
                        .iter()
                        .position(|id| id == &item.id)
                        .unwrap_or(item.dom_order);
                    next_pos != item.dom_order || (idx > 0 && items[idx - 1].dom_order > next_pos)
                })
            });
            if !order_changed {
                return;
            }
            let mut items_sig = self.items;
            if let Ok(mut items) = items_sig.try_write() {
                for item in items.iter_mut() {
                    if let Some(pos) = ordered.iter().position(|id| id == &item.id) {
                        item.dom_order = pos;
                    }
                }
                items.sort_by_key(|item| item.dom_order);
            }
        }
    }

    pub fn register_child_subcontent(&self, id: String) {
        let mut sig = self.child_subcontents;
        if let Ok(mut list) = sig.try_write()
            && !list.contains(&id)
        {
            list.push(id);
        }
    }

    pub fn unregister_child_subcontent(&self, id: &str) {
        let mut sig = self.child_subcontents;
        if let Ok(mut list) = sig.try_write() {
            list.retain(|entry| entry != id);
        }
    }

    pub fn register_branch(&self, id: impl Into<String>) {
        let id = id.into();
        let mut sig = self.branches;
        let already = sig.try_peek().is_ok_and(|list| list.contains(&id));
        if !already
            && let Ok(mut list) = sig.try_write()
            && !list.contains(&id)
        {
            list.push(id.clone());
        }
        if let Some(d) = self.dismiss.try_read().ok().and_then(|h| *h) {
            let current = self.branches();
            d.update_boundaries(&current);
        }
    }

    pub fn unregister_branch(&self, id: &str) {
        let mut sig = self.branches;
        let present = sig
            .try_peek()
            .is_ok_and(|list| list.iter().any(|entry| entry == id));
        if present && let Ok(mut list) = sig.try_write() {
            list.retain(|entry| entry != id);
        }
        if let Some(d) = self.dismiss.try_read().ok().and_then(|h| *h) {
            let current = self.branches();
            d.update_boundaries(&current);
        }
    }

    pub fn branches(&self) -> Vec<String> {
        self.branches
            .try_read()
            .map(|list| list.clone())
            .unwrap_or_default()
    }

    pub fn register_sub_trigger_open(
        &self,
        trigger_id: String,
        hover_open_fn: Rc<dyn Fn()>,
        keyboard_open_fn: Rc<dyn Fn()>,
    ) {
        let mut sig = self.registered_sub_triggers;
        if let Ok(mut list) = sig.try_write() {
            list.retain(|(id, _, _)| id != &trigger_id);
            list.push((trigger_id, hover_open_fn, keyboard_open_fn));
        }
    }

    pub fn unregister_sub_trigger_open(&self, trigger_id: &str) {
        let mut sig = self.registered_sub_triggers;
        if let Ok(mut list) = sig.try_write() {
            list.retain(|(id, _, _)| id != trigger_id);
        }
    }

    pub fn close_other_child_submenus(&self, except_sub_id: Option<&str>) {
        let active = self
            .active_submenu_close
            .try_peek()
            .ok()
            .and_then(|g| g.clone());
        if let Some((active_id, close_fn)) = active
            && except_sub_id != Some(active_id.as_str())
        {
            close_fn();
        }
    }

    /// Walks down active open submenus and, if the deepest open submenu has
    /// `effective_close_parent_on_esc == false`, closes only that submenu and returns `true`.
    pub fn try_close_deepest_submenu_on_esc(&self, root: &MenuRootContext) -> bool {
        if let Some(child_surface) = self
            .active_submenu_surface
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            && child_surface.open.try_peek().is_ok_and(|o| *o)
        {
            if child_surface.try_close_deepest_submenu_on_esc(root) {
                return true;
            }
            let effective_close_parent = root
                .close_parent_on_esc
                .try_peek()
                .ok()
                .and_then(|g| *g)
                .unwrap_or_else(|| {
                    child_surface
                        .close_parent_on_esc
                        .try_peek()
                        .map(|g| *g)
                        .unwrap_or(true)
                });
            if !effective_close_parent
                && let Some(close_fn) = child_surface
                    .on_close_submenu
                    .try_peek()
                    .ok()
                    .and_then(|g| g.clone())
            {
                close_fn();
                return true;
            }
        }
        false
    }

    pub fn is_submenu_grace_blocking(&self, target_item_id: Option<&str>) -> bool {
        if !self.grace_corridor.is_active() {
            return false;
        }
        if let (Some(target), Some(sub)) = (
            target_item_id,
            self.active_corridor_sub
                .try_peek()
                .ok()
                .and_then(|g| g.clone()),
        ) && target == sub.trigger_id
        {
            return false;
        }
        true
    }

    pub fn highlight_item(&self, id: Option<String>, focus_dom: bool, using_keyboard: bool) {
        let is_open = self.open.try_peek().map(|g| *g).unwrap_or(false);
        if self.adapter.require_open_to_highlight() && !is_open {
            return;
        }
        let mut hl = self.highlighted_id;
        let changed = hl.try_peek().map(|g| *g != id).unwrap_or(true);
        if changed {
            if let Ok(mut w) = hl.try_write() {
                *w = id.clone();
            }
            if let Some(cb) = self.on_item_highlighted.try_read().ok().and_then(|s| *s) {
                cb.call(id.clone());
            }
        }
        if focus_dom && is_open {
            let base_req = if using_keyboard {
                FocusRequest::keyboard()
            } else {
                FocusRequest::programmatic()
            };
            if let Some(target_id) = id {
                let prevent_scroll = !using_keyboard;
                let _ = self.host.overlay_focus().focus_target(
                    &HostFocusTarget::Id(target_id.clone()),
                    OverlayFocusRequest::new(base_req.with_prevent_scroll(prevent_scroll))
                        .with_focus_visible(Some(using_keyboard)),
                );
                if using_keyboard {
                    let cid = self
                        .content_id
                        .try_peek()
                        .map(|g| g.clone())
                        .unwrap_or_default();
                    self.adapter.scroll_item_into_view(&cid, &target_id);
                }
            } else {
                let cid = self
                    .content_id
                    .try_peek()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                if !cid.is_empty() {
                    let _ = self.host.overlay_focus().focus_target(
                        &HostFocusTarget::Id(cid),
                        OverlayFocusRequest::new(base_req.with_prevent_scroll(true))
                            .with_focus_visible(Some(using_keyboard)),
                    );
                }
            }
        }
    }

    pub fn focus_edge_item(&self, target: MenuOpenFocusTarget, using_keyboard: bool) {
        self.sync_items_dom_order();
        let items = self
            .items
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        let focus_target = match target {
            MenuOpenFocusTarget::FirstItem => first_enabled_item_id(&items),
            MenuOpenFocusTarget::LastItem => last_enabled_item_id(&items),
            MenuOpenFocusTarget::ContentContainer => None,
            MenuOpenFocusTarget::None => return,
        };
        self.highlight_item(focus_target, true, using_keyboard);
    }

    pub fn apply_open_focus(&self, root: &MenuRootContext) {
        let expected_gen = self.open_focus_gen.get().wrapping_add(1);
        self.open_focus_gen.set(expected_gen);
        self.open_focus_delay.cancel();

        let target_policy = self
            .open_focus_target
            .try_peek()
            .map(|g| *g)
            .unwrap_or(MenuOpenFocusTarget::ContentContainer);
        if target_policy == MenuOpenFocusTarget::None {
            self.pending_open_focus.set(false);
            return;
        }
        if !self.adapter.defer_open_focus_to_next_frame()
            && target_policy == MenuOpenFocusTarget::ContentContainer
            && self.highlighted_id.try_peek().is_ok_and(|g| g.is_some())
        {
            self.pending_open_focus.set(false);
            return;
        }

        let evt = MenuPreventableEvent::empty();
        if let Some(cb) = self.on_open_auto_focus.try_read().ok().and_then(|s| *s) {
            cb.call(evt.clone());
        }
        if evt.is_default_prevented() {
            self.pending_open_focus.set(false);
            return;
        }

        let using_kb = root.using_keyboard.try_peek().map(|g| *g).unwrap_or(false)
            || (!self.adapter.defer_open_focus_to_next_frame()
                && matches!(
                    target_policy,
                    MenuOpenFocusTarget::FirstItem | MenuOpenFocusTarget::LastItem
                ));

        if !self.adapter.defer_open_focus_to_next_frame()
            && self.try_apply_open_focus_attempt(target_policy, using_kb, false)
        {
            self.pending_open_focus.set(false);
            return;
        }

        self.schedule_open_focus_retry(expected_gen, 0, target_policy, using_kb);
    }

    fn try_apply_open_focus_attempt(
        &self,
        target_policy: MenuOpenFocusTarget,
        using_kb: bool,
        allow_fallback_to_container: bool,
    ) -> bool {
        let content_id = self
            .content_id
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        if content_id.is_empty() {
            return false;
        }
        self.sync_items_dom_order();
        if !self.adapter.is_element_connected(&content_id) {
            return false;
        }
        let items = self
            .items
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        let focus_target = match target_policy {
            MenuOpenFocusTarget::FirstItem => first_enabled_item_id(&items),
            MenuOpenFocusTarget::LastItem => last_enabled_item_id(&items),
            MenuOpenFocusTarget::ContentContainer => None,
            MenuOpenFocusTarget::None => return true,
        };
        if matches!(
            target_policy,
            MenuOpenFocusTarget::FirstItem | MenuOpenFocusTarget::LastItem
        ) && focus_target.is_none()
            && !allow_fallback_to_container
        {
            return false;
        }
        self.highlight_item(focus_target, true, using_kb);
        true
    }

    fn schedule_open_focus_retry(
        &self,
        expected_gen: u64,
        attempt: u8,
        target_policy: MenuOpenFocusTarget,
        using_kb: bool,
    ) {
        const MAX_ATTEMPTS: u8 = 5;
        if attempt >= MAX_ATTEMPTS {
            return;
        }
        let surface = self.clone();
        let gen_ref = self.open_focus_gen.clone();
        self.open_focus_delay.schedule_next_frame(move || {
            if gen_ref.get() != expected_gen || !surface.open.try_peek().is_ok_and(|o| *o) {
                return;
            }
            let is_last = attempt + 1 >= MAX_ATTEMPTS;
            if surface.try_apply_open_focus_attempt(target_policy, using_kb, is_last) {
                surface.pending_open_focus.set(false);
            } else {
                surface.schedule_open_focus_retry(
                    expected_gen,
                    attempt + 1,
                    target_policy,
                    using_kb,
                );
            }
        });
    }

    pub fn is_typeahead_active(&self) -> bool {
        let now_ms = self.host.clock().now_ms().unwrap_or(0);
        self.typeahead
            .try_read()
            .map(|buf| buf.is_active(now_ms))
            .unwrap_or(false)
    }

    pub fn reset_typeahead(&self) {
        self.typeahead_delay.cancel();
        let mut ta = self.typeahead;
        if let Ok(mut w) = ta.try_write() {
            w.reset();
        }
    }

    pub fn push_typeahead_char(&self, ch: char, using_keyboard: bool) -> bool {
        self.sync_items_dom_order();
        let now_ms = self.host.clock().now_ms().unwrap_or(0);
        let items = self
            .items
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        let candidates: Vec<TypeaheadCandidate<'_>> = items
            .iter()
            .map(|item| TypeaheadCandidate::label_only(&item.id, &item.text_value, item.disabled))
            .collect();
        let current = self.current_highlighted_id();

        let matched = {
            let mut ta = self.typeahead;
            let Ok(mut buf) = ta.try_write() else {
                return false;
            };
            buf.push_char(ch, now_ms, &candidates, current.as_deref())
        };

        if let Some(target_id) = matched {
            self.highlight_item(Some(target_id), true, using_keyboard);
        }

        let is_active = self.is_typeahead_active();
        if is_active {
            let surface = self.clone();
            self.typeahead_delay
                .schedule(MENU_TYPEAHEAD_TIMEOUT_MS, move || {
                    surface.reset_typeahead();
                });
            true
        } else {
            false
        }
    }

    /// Recomputes whether a coalesced `pointerleave` horizontal delta (`clientX - last_pointer_x`)
    /// is moving strictly away from the target submenu surface.
    pub fn is_pointer_leaving_away_from_submenu(
        side: PlacementSide,
        delta_x: f64,
        from_content_to_trigger: bool,
    ) -> bool {
        if from_content_to_trigger {
            match side {
                PlacementSide::Right => delta_x > SUBMENU_INTENT_MIN_PROGRESS_PX,
                PlacementSide::Left => delta_x < -SUBMENU_INTENT_MIN_PROGRESS_PX,
                _ => false,
            }
        } else {
            match side {
                PlacementSide::Right => delta_x < -SUBMENU_INTENT_MIN_PROGRESS_PX,
                PlacementSide::Left => delta_x > SUBMENU_INTENT_MIN_PROGRESS_PX,
                _ => false,
            }
        }
    }

    pub fn start_corridor(
        &self,
        mut sub: ActiveCorridorSubmenu,
        exit_point: Point2D,
        from_content_to_trigger: bool,
    ) {
        let Some(trigger_rect) = self.host.overlay_pointer().element_rect(&sub.trigger_id) else {
            return;
        };
        let Some(content_rect) = self.host.overlay_pointer().element_rect(&sub.content_id) else {
            return;
        };

        if (!from_content_to_trigger && content_rect.contains_point(exit_point))
            || (from_content_to_trigger && trigger_rect.contains_point(exit_point))
        {
            self.record_pointer(exit_point.x, exit_point.y);
            self.clear_corridor();
            return;
        }

        let trigger_center_x = trigger_rect.left() + trigger_rect.width * 0.5;
        let content_center_x = content_rect.left() + content_rect.width * 0.5;
        let side = if content_rect.right() <= trigger_rect.left() + 1.0 {
            PlacementSide::Left
        } else if content_rect.left() >= trigger_rect.right() - 1.0 {
            PlacementSide::Right
        } else if (content_center_x - trigger_center_x).abs() >= 1.0 {
            if content_center_x < trigger_center_x {
                PlacementSide::Left
            } else {
                PlacementSide::Right
            }
        } else {
            sub.side
        };
        sub.side = side;

        let delta_x = self
            .last_pointer
            .try_read()
            .ok()
            .and_then(|g| *g)
            .map(|prev| exit_point.x - prev.x);
        if let Some(delta_x) = delta_x
            && Self::is_pointer_leaving_away_from_submenu(side, delta_x, from_content_to_trigger)
        {
            self.record_pointer(exit_point.x, exit_point.y);
            if !from_content_to_trigger {
                let mut active_sig = self.active_corridor_sub;
                if let Ok(mut w) = active_sig.try_write() {
                    *w = Some(sub);
                }
                self.disengage_corridor_and_close(Some(exit_point));
            }
            return;
        }
        self.record_pointer(exit_point.x, exit_point.y);

        let (from_rect, to_rect, timeout_ms) = if from_content_to_trigger {
            (
                content_rect,
                expand_rect2d(&trigger_rect, MENU_SUBMENU_CORRIDOR_BUFFER_PX),
                MENU_SUBMENU_RETURN_DISENGAGE_MS,
            )
        } else {
            (
                inset_rect2d(&trigger_rect, MENU_SUBMENU_TRIGGER_INSET_PX),
                content_rect,
                MENU_SUBMENU_CORRIDOR_FALLBACK_MS,
            )
        };

        let transit = GraceTransit::new(
            exit_point,
            from_rect,
            to_rect,
            Some(MENU_SUBMENU_GRACE_PADDING_PX),
            false,
        );

        let mut active_sig = self.active_corridor_sub;
        if let Ok(mut w) = active_sig.try_write() {
            *w = Some(sub);
        }

        let surface_cb = self.clone();
        self.grace_corridor
            .start(transit, Some(timeout_ms), move |outcome| match outcome {
                GraceCorridorOutcome::InTransit(_) => {}
                GraceCorridorOutcome::ReachedTarget(_) => {
                    surface_cb.clear_corridor();
                }
                GraceCorridorOutcome::ExitedCorridor(pt) => {
                    surface_cb.disengage_corridor_and_close(Some(pt));
                }
                GraceCorridorOutcome::Stalled => {
                    surface_cb.disengage_corridor_and_close(None);
                }
            });
    }

    pub fn clear_corridor(&self) {
        self.grace_corridor.clear();
        let mut active_sig = self.active_corridor_sub;
        if active_sig.try_peek().is_ok_and(|g| g.is_some())
            && let Ok(mut w) = active_sig.try_write()
        {
            *w = None;
        }
    }

    fn disengage_corridor_and_close(&self, pointer: Option<Point2D>) {
        let sub = self
            .active_corridor_sub
            .try_peek()
            .ok()
            .and_then(|g| g.clone());
        self.clear_corridor();
        if let Some(ref sub) = sub {
            (sub.close_sub)();
        }
        let mut matched_item = false;
        if let Some(pt) = pointer {
            let items = self
                .items
                .try_peek()
                .map(|g| g.clone())
                .unwrap_or_default();
            for item in items {
                if self
                    .host
                    .overlay_pointer()
                    .element_rect(&item.id)
                    .is_some_and(|r| r.contains_point(pt))
                {
                    if item.disabled {
                        matched_item = true;
                        self.highlight_item(None, true, false);
                    } else {
                        matched_item = true;
                        self.highlight_item(Some(item.id.clone()), true, false);
                        if let Ok(triggers) = self.registered_sub_triggers.try_peek()
                            && let Some((_, hover_open_fn, _)) =
                                triggers.iter().find(|(tid, _, _)| tid == &item.id)
                        {
                            hover_open_fn();
                        }
                    }
                    break;
                }
            }
        }
        if !matched_item && let Some(sub) = sub {
            let pointer_in_trigger = pointer.is_some_and(|pt| {
                self.host
                    .overlay_pointer()
                    .element_rect(&sub.trigger_id)
                    .is_some_and(|r| r.contains_point(pt))
            });
            if !pointer_in_trigger
                && self.current_highlighted_id().as_deref() == Some(sub.trigger_id.as_str())
            {
                let focus_container = self.open.try_peek().is_ok_and(|o| *o);
                self.highlight_item(None, focus_container, false);
            }
        }
    }

    pub fn handle_keydown(&self, evt: &KeyboardEvent, root: &MenuRootContext) {
        if is_ime_composing_key(evt) {
            return;
        }
        if evt.modifiers().ctrl() || evt.modifiers().alt() || evt.modifiers().meta() {
            return;
        }
        let Some(key) = translate_menu_key(&evt.key()) else {
            return;
        };
        let using_kb = true;
        let is_tab_shift = evt.modifiers().shift();
        self.sync_items_dom_order();

        let items = self
            .items
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        let highlighted_id = self.current_highlighted_id();
        let highlighted_entry = highlighted_id
            .as_deref()
            .and_then(|hid| items.iter().find(|i| i.id == hid));
        let on_sub_trigger = highlighted_entry.is_some_and(|entry| {
            !entry.disabled && entry.kind == MenuItemKind::SubTrigger
        });

        // Menubar cross-menu ArrowLeft / ArrowRight hook (`MB-6`)
        if let Some(bridge) = root.menubar_bridge.as_ref()
            && (bridge.on_cross_menu_arrow)(key, on_sub_trigger, self.is_submenu)
        {
            evt.prevent_default();
            evt.stop_propagation();
            return;
        }

        // Escape dismisses full menu tree back to root trigger (or deepest submenu when opted out)
        if matches!(key, MenuKey::Escape) {
            let effective_close_parent_on_esc = if self.is_submenu {
                let default_close_parent = self
                    .close_parent_on_esc
                    .try_peek()
                    .map(|g| *g)
                    .unwrap_or(true);
                root.effective_close_parent_on_esc(default_close_parent)
            } else {
                true
            };

            if self.adapter.is_host_bridge_handling_escape() {
                if self.is_submenu {
                    let sub_beh = self
                        .escape_key_down_behavior
                        .try_peek()
                        .map(|g| *g)
                        .unwrap_or(DismissBehavior::Close);
                    if !sub_beh.dismisses() {
                        evt.prevent_default();
                        return;
                    }
                    let esc_evt = MenuPreventableEvent::empty();
                    if let Some(cb) = self.on_escape_key_down.try_read().ok().and_then(|s| *s) {
                        cb.call(esc_evt.clone());
                        if esc_evt.is_default_prevented() {
                            evt.prevent_default();
                            return;
                        }
                    }
                    if !effective_close_parent_on_esc {
                        evt.prevent_default();
                        evt.stop_propagation();
                        if let Some(close_fn) = self
                            .on_close_submenu
                            .try_peek()
                            .ok()
                            .and_then(|g| g.clone())
                        {
                            close_fn();
                        }
                        return;
                    }
                }
                return;
            }

            let root_cid = root.root_surface.current_content_id();
            if self.adapter.is_overlay_escape_consumed()
                || !self.adapter.is_topmost_overlay_layer(&root_cid)
            {
                return;
            }
            let escape_behavior = self
                .escape_key_down_behavior
                .try_peek()
                .map(|g| *g)
                .unwrap_or(DismissBehavior::Close);
            if escape_behavior == DismissBehavior::DeferOtherwiseIgnore {
                return;
            }
            if !escape_behavior.bubbles() {
                evt.prevent_default();
                evt.stop_propagation();
            }
            let esc_evt = MenuPreventableEvent::empty();
            if let Some(cb) = self.on_escape_key_down.try_read().ok().and_then(|s| *s) {
                cb.call(esc_evt.clone());
            } else if self.is_submenu
                && let Some(cb) = root
                    .root_surface
                    .on_escape_key_down
                    .try_read()
                    .ok()
                    .and_then(|s| *s)
            {
                cb.call(esc_evt.clone());
            }
            if !escape_behavior.bubbles() {
                self.adapter.mark_overlay_escape_consumed();
            }
            if escape_behavior.dismisses() && !esc_evt.is_default_prevented() {
                if self.is_submenu && !effective_close_parent_on_esc {
                    if let Some(close_fn) = self
                        .on_close_submenu
                        .try_peek()
                        .ok()
                        .and_then(|g| g.clone())
                    {
                        close_fn();
                    }
                } else {
                    let change_evt = ChangeEvent::new(
                        false,
                        ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard),
                    );
                    let _ = root.close_menu_tree_with_event(true, &change_evt);
                }
            }
            return;
        }

        // Typeahead search (Space only continues an active typeahead search; idle Space activates)
        match key {
            MenuKey::Space if self.is_typeahead_active() => {
                evt.prevent_default();
                evt.stop_propagation();
                self.push_typeahead_char(' ', using_kb);
                return;
            }
            MenuKey::Char(ch) => {
                evt.prevent_default();
                evt.stop_propagation();
                self.push_typeahead_char(ch, using_kb);
                return;
            }
            _ => {}
        }

        let loop_focus = self.loop_focus.try_peek().map(|g| *g).unwrap_or(true);
        let step = resolve_menu_navigation(
            &items,
            highlighted_id.as_deref(),
            key,
            root.direction(),
            loop_focus,
            root.is_modal(),
            self.is_submenu,
            is_tab_shift,
        );

        match step {
            MenuNavigationStep::None => {}
            MenuNavigationStep::HighlightItem { id } => {
                evt.prevent_default();
                evt.stop_propagation();
                self.highlight_item(Some(id), true, using_kb);
            }
            MenuNavigationStep::FocusContentContainer => {
                evt.prevent_default();
                evt.stop_propagation();
                self.highlight_item(None, true, using_kb);
            }
            MenuNavigationStep::TabTrap => {
                evt.prevent_default();
                evt.stop_propagation();
            }
            MenuNavigationStep::TabOut { forward } => {
                evt.prevent_default();
                evt.stop_propagation();
                let trigger_id = root
                    .trigger_id
                    .try_peek()
                    .map(|g| g.clone())
                    .unwrap_or_else(|_| root.relationships.trigger_id().to_owned());
                let open_menu_ids = collect_open_menu_ids(root);
                self.adapter.focus_adjacent_tabbable_outside_menus(
                    self.host,
                    &trigger_id,
                    &open_menu_ids,
                    forward,
                );
                root.close_menu_tree(false);
            }
            MenuNavigationStep::OpenSubmenuAndFocusFirst { sub_trigger_id } => {
                evt.prevent_default();
                evt.stop_propagation();
                if let Ok(triggers) = self.registered_sub_triggers.try_peek()
                    && let Some((_, _, kb_open_fn)) =
                        triggers.iter().find(|(tid, _, _)| tid == &sub_trigger_id)
                {
                    kb_open_fn();
                }
            }
            MenuNavigationStep::CloseSubmenuAndFocusTrigger => {
                evt.prevent_default();
                evt.stop_propagation();
                if let Some(close_fn) = self
                    .on_close_submenu
                    .try_peek()
                    .ok()
                    .and_then(|g| g.clone())
                {
                    close_fn();
                }
            }
            MenuNavigationStep::CloseRootMenu => {
                evt.prevent_default();
                evt.stop_propagation();
                root.close_menu_tree(true);
            }
        }
    }

    pub fn stop_monitors(&self) {
        if let Some(p) = self.presence.try_read().ok().and_then(|h| *h) {
            p.stop();
        }
        if let Some(f) = self.floating.try_read().ok().and_then(|h| *h) {
            f.clear();
        }
        if let Some(d) = self.dismiss.try_read().ok().and_then(|h| *h) {
            d.unregister();
        }
        self.clear_corridor();
        self.typeahead_delay.cancel();
        self.open_focus_delay.cancel();
    }

    /// Registers an active child submenu on this parent surface and closes any other open sibling
    /// submenu.
    pub fn activate_child_submenu(
        &self,
        sub_id: &str,
        sub_surface: &MenuSurfaceRuntime,
        fallback_content_id: &str,
        close_fn: Rc<dyn Fn()>,
    ) {
        self.close_other_child_submenus(Some(sub_id));
        let mut active = self.active_submenu_id;
        let _ = active.try_write().map(|mut w| *w = Some(sub_id.to_owned()));
        let mut active_surf = self.active_submenu_surface;
        let _ = active_surf
            .try_write()
            .map(|mut w| *w = Some(sub_surface.clone()));
        let mut close_sig = self.active_submenu_close;
        let _ = close_sig
            .try_write()
            .map(|mut w| *w = Some((sub_id.to_owned(), close_fn)));
        self.register_child_subcontent(
            sub_surface
                .content_id
                .try_peek()
                .ok()
                .map(|g| g.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| fallback_content_id.to_owned()),
        );
    }

    /// Unregisters a closing child submenu from this parent surface.
    pub fn deactivate_child_submenu(
        &self,
        sub_id: &str,
        sub_surface: &MenuSurfaceRuntime,
        fallback_content_id: &str,
    ) {
        sub_surface.close_other_child_submenus(None);
        let mut active = self.active_submenu_id;
        if active.try_peek().is_ok_and(|g| g.as_deref() == Some(sub_id)) {
            let _ = active.try_write().map(|mut w| *w = None);
        }
        let mut active_surf = self.active_submenu_surface;
        if active_surf
            .try_peek()
            .is_ok_and(|g| g.as_ref().is_some_and(|s| s.surface_key == sub_id))
        {
            let _ = active_surf.try_write().map(|mut w| *w = None);
        }
        let mut close_sig = self.active_submenu_close;
        if close_sig
            .try_peek()
            .is_ok_and(|g| g.as_ref().is_some_and(|(id, _)| id == sub_id))
        {
            let _ = close_sig.try_write().map(|mut w| *w = None);
        }
        self.unregister_child_subcontent(fallback_content_id);
        if let Ok(live_cid) = sub_surface.content_id.try_peek()
            && live_cid.as_str() != fallback_content_id
        {
            self.unregister_child_subcontent(&live_cid);
        }
    }
}

/// Provide host-neutral lifecycle hooks (`use_presence_with_keep_mounted_and_host`,
/// `use_floating_layer_with_host`, `use_overlay_dismiss_layer_with_host`,
/// `use_overlay_focus_scope_with_host`, window blur, open/close focus transitions) for a root or
/// submenu [`MenuSurfaceRuntime`].
pub fn use_menu_surface_lifecycle_with_host(
    surface: MenuSurfaceRuntime,
    root: MenuRootContext,
    on_presence_unmounted: Option<Rc<dyn Fn()>>,
) {
    let host = surface.host();
    let adapter = surface.adapter();
    let is_open = (surface.open)();
    let content_id = surface.current_content_id();
    let wrapper_id = surface.current_wrapper_id();
    let portal_id_opt = surface.portal_id.read().clone();
    let is_static = *surface.is_static_surface.read();

    // 1. Presence (`use_presence_with_keep_mounted_and_host` + Menubar fast-switch skip `MB-5`)
    let keep_mounted = *surface.keep_mounted.read();
    let on_complete = (!surface.is_submenu).then(|| {
        let complete_slot = root.on_open_change_complete;
        EventHandler::new(move |open: bool| {
            if let Some(cb) = complete_slot.try_read().ok().and_then(|s| *s) {
                cb.call(open);
            }
        })
    });
    let presence = use_presence_with_keep_mounted_and_host(
        host,
        is_open,
        &content_id,
        true,
        keep_mounted,
        on_complete,
    );
    if !is_open && root.skip_exit_animation.try_peek().is_ok_and(|s| *s) {
        if let Some(cycle) = presence.active_close_cycle() {
            presence.complete_close_cycle(cycle);
        }
        let mut skip_sig = root.skip_exit_animation;
        let _ = skip_sig.try_write().map(|mut w| *w = false);
        if let Some(ref on_unmount) = on_presence_unmounted {
            on_unmount();
        }
    }
    let mut presence_slot = surface.presence;
    presence_slot.set(Some(presence));

    // Clear host placement once presence settles to Unmounted.
    let presence_state = presence.state();
    if let Some(on_unmount) = on_presence_unmounted {
        use_effect(use_reactive(
            (&is_open, &presence_state),
            move |(open_now, p_state)| {
                if !open_now && p_state == PresenceState::Unmounted {
                    on_unmount();
                }
            },
        ));
    }

    // 2. Floating layer (`Pull` on DOM + `HostPush` on GPU, supporting both `Element` and
    //    `VirtualRect` anchors for `ContextMenu`)
    let should_render = surface.should_render_content();
    let registered_positioner_id = surface
        .positioner_id
        .read()
        .clone()
        .filter(|id| !id.is_empty());

    if adapter.manage_floating_in_lifecycle() {
        let custom_anchor = surface
            .custom_anchor
            .read()
            .clone()
            .filter(|id| !id.is_empty());
        let has_custom_anchor = custom_anchor.is_some();
        let anchor_id = custom_anchor.unwrap_or_else(|| surface.anchor_id.read().clone());
        let virtual_anchor_is_touch = *root.virtual_anchor_is_touch.read();
        let virtual_anchor = if !surface.is_submenu
            && !has_custom_anchor
            && root.variant == MenuVariant::ContextMenu
        {
            (*root.virtual_anchor.read()).map(|(x, y)| {
                let rect = VirtualAnchorPoint::new(x, y).to_rect(virtual_anchor_is_touch);
                (
                    rect.x(),
                    rect.y(),
                    rect.width(),
                    rect.height(),
                    (!anchor_id.is_empty()).then(|| anchor_id.clone()),
                )
            })
        } else {
            None
        };
        let effective_position_method = if virtual_anchor.is_some() {
            FloatingPositionMethod::Fixed
        } else {
            (*surface.position_method.read())
                .unwrap_or_else(|| host.overlay_floating().default_position_method())
        };
        let floating_target_id = registered_positioner_id
            .clone()
            .unwrap_or_else(|| content_id.clone());
        let effective_wrapper_id = registered_positioner_id
            .clone()
            .unwrap_or_else(|| wrapper_id.clone());
        let mut floating_spec =
            FloatingMonitorSpec::new_with_host(host, anchor_id, floating_target_id);
        floating_spec.wrapper_id = Some(effective_wrapper_id);
        floating_spec.position_method = effective_position_method;
        floating_spec.virtual_anchor = virtual_anchor;
        floating_spec.arrow_id = surface.arrow_id.read().clone();
        floating_spec.arrow_dimensions = Some(*surface.arrow_dimensions.read());
        floating_spec.boundary_id = surface.collision_boundary.read().clone();
        floating_spec.side = *surface.side.read();
        floating_spec.align = *surface.align.read();
        floating_spec.direction = root.direction();
        floating_spec.side_offset = *surface.side_offset.read();
        floating_spec.align_offset = *surface.align_offset.read();
        floating_spec.avoid_collisions = *surface.avoid_collisions.read();
        floating_spec.collision_padding = *surface.collision_padding.read();
        floating_spec.collision_avoidance = *surface.collision_avoidance.read();
        floating_spec.arrow_padding = *surface.arrow_padding.read();
        floating_spec.hide_when_detached = *surface.hide_when_detached.read();
        floating_spec.sticky = matches!(*surface.sticky.read(), StickyStrategy::Always);
        floating_spec.namespace = Some(root.variant.geometry_namespace().to_owned());
        floating_spec.emit_unprefixed_vars = true;
        floating_spec.adaptive_origin = *surface.adaptive_origin.read();
        floating_spec.include_arrow_height_in_offset =
            (*surface.include_arrow_height_in_offset.read()).unwrap_or(false);
        floating_spec.scroll_policy = FloatingScrollPolicy::Reposition;
        floating_spec.update_mode = adapter.floating_update_mode();

        let floating = use_floating_layer_with_host(
            host,
            is_open && should_render && !is_static,
            floating_spec,
            None,
        );
        let mut floating_slot = surface.floating;
        floating_slot.set(Some(floating));

        use_effect(use_reactive((&should_render,), move |(render,)| {
            if !render {
                floating.clear();
            }
        }));
    }

    // 3. Content key tracking for viewport/auto-resize transitions
    if !surface.is_submenu {
        let active_tid = root.resolved_anchor_id();
        let payload_nonce = root
            .handle
            .try_read()
            .ok()
            .and_then(|h| h.as_ref().and_then(|handle| handle.raw_payload().map(|p| p.id())))
            .unwrap_or(0);
        let current_content_key = format!("{active_tid}:{payload_nonce}");
        let mut ck_sig = root.content_key;
        sync_signal(&mut ck_sig, current_content_key);
    }

    // 4. Dismissable layer (when managed by core lifecycle)
    if adapter.register_root_dismiss_layer() {
        let is_modal = root.is_modal();
        let subcontents = surface.child_subcontents.read().clone();
        let branches = surface.branches.read().clone();

        let mut boundaries = vec![content_id.clone(), wrapper_id.clone()];
        if let Some(ref pid) = registered_positioner_id
            && !boundaries.contains(pid)
        {
            boundaries.push(pid.clone());
        }
        if let Some(ref pid) = portal_id_opt
            && !boundaries.contains(pid)
        {
            boundaries.push(pid.clone());
        }
        for cid in &subcontents {
            if !boundaries.contains(cid) {
                boundaries.push(cid.clone());
            }
        }
        for bid in &branches {
            if !boundaries.contains(bid) {
                boundaries.push(bid.clone());
            }
        }
        let trigger_id = root.trigger_id.read().clone();
        match root.variant {
            MenuVariant::Menu => {
                if !trigger_id.is_empty() && !boundaries.contains(&trigger_id) {
                    boundaries.push(trigger_id);
                }
                if !is_modal {
                    for tid in root.registered_trigger_ids.read().iter() {
                        if !boundaries.contains(tid) {
                            boundaries.push(tid.clone());
                        }
                    }
                    if let Some(ref handle) = *root.handle.read() {
                        for tid in handle.registered_trigger_ids() {
                            if !boundaries.contains(&tid) {
                                boundaries.push(tid);
                            }
                        }
                    }
                }
            }
            MenuVariant::Menubar => {
                if let Some(bridge) = root.menubar_bridge.as_ref() {
                    for tid in (bridge.all_trigger_ids)() {
                        if !boundaries.contains(&tid) {
                            boundaries.push(tid);
                        }
                    }
                }
            }
            MenuVariant::ContextMenu => {}
        }

        let escape_behavior = *surface.escape_key_down_behavior.read();
        let outside_behavior = *surface.interact_outside_behavior.read();
        let dismiss_cfg = OverlayDismissConfig::new(content_id.clone())
            .with_boundaries(boundaries)
            .with_modal(is_modal)
            .with_escape_behavior(escape_behavior)
            .with_pointer_down_outside_behavior(outside_behavior)
            .with_focus_outside_behavior(outside_behavior)
            .with_disable_outside_pointer_events(false);

        let esc_slot = surface.on_escape_key_down;
        let pd_slot = surface.on_pointer_down_outside;
        let fo_slot = surface.on_focus_outside;
        let io_slot = surface.on_interact_outside;
        let esc_beh_sig = surface.escape_key_down_behavior;
        let out_beh_sig = surface.interact_outside_behavior;
        let dismiss_root = root.clone();
        let dismiss_callbacks = DismissCallbacks {
            on_escape_key_down: Some(EventHandler::new(move |evt: EscapeKeyDownEvent| {
                if let Some(cb) = esc_slot.try_read().ok().and_then(|s| *s) {
                    cb.call(evt.clone());
                }
                let beh = esc_beh_sig
                    .try_read()
                    .map(|g| *g)
                    .unwrap_or(DismissBehavior::Close);
                if !beh.dismisses() {
                    evt.prevent_default();
                }
            })),
            on_pointer_down_outside: Some(EventHandler::new(
                move |evt: PointerDownOutsideEvent| {
                    if let Some(cb) = pd_slot.try_read().ok().and_then(|s| *s) {
                        cb.call(evt.clone());
                    }
                    let beh = out_beh_sig
                        .try_read()
                        .map(|g| *g)
                        .unwrap_or(DismissBehavior::Close);
                    if !beh.dismisses() {
                        evt.prevent_default();
                    }
                },
            )),
            on_focus_outside: Some(EventHandler::new(move |evt: FocusOutsideEvent| {
                if let Some(cb) = fo_slot.try_read().ok().and_then(|s| *s) {
                    cb.call(evt.clone());
                }
                let beh = out_beh_sig
                    .try_read()
                    .map(|g| *g)
                    .unwrap_or(DismissBehavior::Close);
                if !beh.dismisses() {
                    evt.prevent_default();
                }
            })),
            on_interact_outside: Some(EventHandler::new(move |evt: InteractOutsideEvent| {
                if let Some(cb) = io_slot.try_read().ok().and_then(|s| *s) {
                    cb.call(evt.clone());
                }
                let beh = out_beh_sig
                    .try_read()
                    .map(|g| *g)
                    .unwrap_or(DismissBehavior::Close);
                if !beh.dismisses() {
                    evt.prevent_default();
                }
            })),
            on_dismiss: None,
        };
        let on_dismiss_details = Some(EventHandler::new(
            move |(evt, change_evt): (DismissEvent, ChangeEvent<bool>)| match evt {
                DismissEvent::Escape => {
                    if !dismiss_root
                        .root_surface
                        .try_close_deepest_submenu_on_esc(&dismiss_root)
                    {
                        let _ = dismiss_root.close_menu_tree_with_event(true, &change_evt);
                    }
                }
                DismissEvent::PointerDownOutside | DismissEvent::FocusOutside => {
                    let focus_trigger = matches!(evt, DismissEvent::PointerDownOutside)
                        && !dismiss_root.is_opened_via_hover();
                    let _ = dismiss_root.close_menu_tree_with_event(focus_trigger, &change_evt);
                }
            },
        ));
        let dismiss_handle = use_overlay_dismiss_layer_with_host(
            host,
            !surface.is_submenu && is_open,
            dismiss_cfg,
            dismiss_callbacks,
            on_dismiss_details,
        );
        let mut dismiss_slot = surface.dismiss;
        dismiss_slot.set(Some(dismiss_handle));
    }

    // 5. Focus scope (`use_overlay_focus_scope_with_host`)
    let oa_slot = surface.on_open_auto_focus;
    let ca_slot = surface.on_close_auto_focus;
    let final_focus = surface
        .final_focus_target_id
        .try_read()
        .ok()
        .and_then(|g| g.clone())
        .filter(|id| !id.is_empty());
    let has_explicit_final_focus = final_focus.is_some();
    let trig_id = final_focus.unwrap_or_else(|| {
        root.trigger_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| root.relationships.trigger_id().to_owned())
    });
    let mut focus_cfg = OverlayFocusScopeConfig::new(content_id);
    focus_cfg.auto_focus_on_open = false;
    focus_cfg.restore_focus_on_close = !surface.is_submenu;
    focus_cfg.explicit_restore_target = !surface.is_submenu && has_explicit_final_focus;
    focus_cfg.restore_target_id = (!surface.is_submenu
        && (has_explicit_final_focus || root.variant != MenuVariant::ContextMenu))
        .then_some(trig_id);
    let focus_scope = use_overlay_focus_scope_with_host(
        host,
        is_open,
        focus_cfg,
        Some(EventHandler::new(move |evt| {
            if let Some(cb) = oa_slot.try_read().ok().and_then(|s| *s) {
                cb.call(evt);
            }
        })),
        Some(EventHandler::new(move |evt| {
            if let Some(cb) = ca_slot.try_read().ok().and_then(|s| *s) {
                cb.call(evt);
            }
        })),
    );
    let mut focus_slot = surface.focus_scope;
    focus_slot.set(Some(focus_scope));

    // 6. Window blur dismiss (`M-15`)
    let blur_guard: GuardSlot = use_guard_slot();
    {
        let blur_root = root.clone();
        let is_root_menu = !surface.is_submenu;
        let dismiss_on_blur =
            *root.dismiss_on_window_blur.read() || adapter.always_dismiss_on_window_blur();
        use_effect(use_reactive(
            (&is_open, &dismiss_on_blur),
            move |(open_now, blur_enabled)| {
                if is_root_menu && open_now && blur_enabled {
                    let br = blur_root.clone();
                    blur_guard.arm_with(move |_| {
                        adapter.subscribe_window_blur(Rc::new(move || {
                            if let Some(bridge) = br.menubar_bridge.as_ref() {
                                (bridge.close_menubar)();
                            } else {
                                br.close_menu_tree(false);
                            }
                        }))
                    });
                } else {
                    blur_guard.clear();
                }
            },
        ));
    }

    // 7. Open / close focus transitions, typeahead reset, and drag-to-select cleanup
    {
        let focus_surface = surface.clone();
        let focus_root = root.clone();
        use_effect(use_reactive((&is_open,), move |(open_now,)| {
            if !open_now {
                let next_gen = focus_surface.open_focus_gen.get().wrapping_add(1);
                focus_surface.open_focus_gen.set(next_gen);
                focus_surface.open_focus_delay.cancel();
                focus_surface.pending_open_focus.set(false);
                focus_surface.reset_typeahead();
                focus_surface.clear_corridor();
                focus_surface.clear_opened_by_pointer_down();
                if focus_surface.adapter.require_open_to_highlight() {
                    let mut hl = focus_surface.highlighted_id;
                    if hl.try_peek().is_ok_and(|g| g.is_some()) {
                        let _ = hl.try_write().map(|mut w| *w = None);
                    }
                    let mut pr = focus_surface.pressed_item;
                    if pr.try_peek().is_ok_and(|g| g.is_some()) {
                        let _ = pr.try_write().map(|mut w| *w = None);
                    }
                } else {
                    focus_surface.highlight_item(None, false, false);
                }

                let armed = focus_surface
                    .focus_on_open_armed
                    .try_peek()
                    .map(|g| *g)
                    .unwrap_or(false);
                if armed {
                    let mut arm_sig = focus_surface.focus_on_open_armed;
                    let _ = arm_sig.try_write().map(|mut w| *w = false);

                    if !focus_surface.is_submenu {
                        let ignore = focus_root
                            .ignore_close_auto_focus
                            .try_peek()
                            .map(|g| *g)
                            .unwrap_or(false);

                        let mut outside_ptr_slot = focus_root.last_dismiss_was_outside_pointer;
                        let was_outside_ptr = outside_ptr_slot
                            .try_write()
                            .map(|mut w| std::mem::replace(&mut *w, false))
                            .unwrap_or(false);

                        if !ignore {
                            let using_kb = focus_root
                                .using_keyboard
                                .try_peek()
                                .map(|g| *g)
                                .unwrap_or(false);
                            if adapter.restore_close_focus_via_simple_apply() {
                                focus_scope.apply_close_focus(!using_kb);
                            } else {
                                let mode = if was_outside_ptr && !focus_root.is_modal() {
                                    FocusReturnMode::Later
                                } else {
                                    FocusReturnMode::Immediate
                                };
                                let outcome = focus_scope.apply_close_focus_with_options(
                                    !using_kb,
                                    mode,
                                    None,
                                    None,
                                );
                                if !outcome.prevented
                                    && !outcome.restored
                                    && focus_root.variant == MenuVariant::ContextMenu
                                    && outcome.location == CloseFocusLocation::Inside
                                {
                                    adapter.blur_focus();
                                }
                            }
                        }

                        let mut ig = focus_root.ignore_close_auto_focus;
                        let _ = ig.try_write().map(|mut w| *w = false);
                    }
                }
                return;
            }

            let mut arm_sig = focus_surface.focus_on_open_armed;
            let was_armed = arm_sig.try_peek().map(|g| *g).unwrap_or(false);
            if !was_armed {
                let _ = arm_sig.try_write().map(|mut w| *w = true);
                if !focus_surface.is_submenu {
                    let mut ig = focus_root.ignore_close_auto_focus;
                    let _ = ig.try_write().map(|mut w| *w = false);
                    let mut outside_ptr = focus_root.last_dismiss_was_outside_pointer;
                    let _ = outside_ptr.try_write().map(|mut w| *w = false);
                }
                focus_surface.pending_open_focus.set(true);
                focus_surface.apply_open_focus(&focus_root);
            }
        }));
    }

    let cleanup_surface = surface;
    use_drop(move || {
        cleanup_surface.clear_corridor();
        cleanup_surface.typeahead_delay.cancel();
        cleanup_surface.open_focus_delay.cancel();
    });
}

/// Shared context for descendant items/groups/indicators inside either `Content` or `SubContent`.
#[derive(Clone)]
pub struct MenuSurfaceContext<S = MenuSurfaceRuntime> {
    pub surface: S,
    pub parent_surface: Option<S>,
    pub close_this_submenu: Option<Rc<dyn Fn(bool)>>,
}

/// Group context providing automatic `aria-labelledby` linkage between `Group` and `GroupHeading`.
#[derive(Clone)]
pub struct MenuGroupContext {
    pub group_id: String,
    pub heading_id: Signal<Option<String>>,
    pub default_heading_id: String,
}

/// Checkbox group context supporting `MenuCheckboxGroup` multi-select.
#[derive(Clone)]
pub struct MenuCheckboxGroupContext {
    pub value: Signal<Vec<String>>,
    pub disabled: Signal<bool>,
    pub on_toggle: Rc<dyn Fn(&str)>,
}

/// Radio group context supporting `MenuRadioGroup` single-select.
#[derive(Clone)]
pub struct MenuRadioGroupContext {
    pub value: Signal<String>,
    pub disabled: Signal<bool>,
    pub on_select_value: Rc<dyn Fn(&str)>,
}

/// Reactive indicator state provided by `CheckboxItem` and `RadioItem` to `ItemIndicator`.
#[derive(Clone, Copy, PartialEq)]
pub struct MenuIndicatorContext {
    pub checked: Signal<CheckedState>,
    pub disabled: Signal<bool>,
    pub highlighted: Signal<bool>,
}

/// Reads the typed payload from the attached [`AnyMenuHandle`] of a [`MenuRootContext`].
pub fn use_menu_payload_from_root<P: Clone + 'static>(root: &MenuRootContext) -> Option<P> {
    let handle = root.handle.read().clone()?;
    let _version = use_overlay_handle_version(Some(&handle));
    handle
        .raw_payload()
        .and_then(|payload| payload.downcast_cloned::<P>())
}

/// Collects open menu container IDs for Tab-out exclusion.
pub fn collect_open_menu_ids(root: &MenuRootContext) -> Vec<String> {
    let mut ids = vec![
        root.root_surface.current_content_id(),
        root.root_surface.current_wrapper_id(),
    ];
    if let Ok(subcontents) = root.root_surface.child_subcontents.try_peek() {
        for cid in subcontents.iter() {
            if !ids.contains(cid) {
                ids.push(cid.clone());
            }
        }
    }
    for bid in root.adapter.extra_open_menu_ids(root) {
        if !ids.contains(&bid) {
            ids.push(bid);
        }
    }
    ids.retain(|id| !id.is_empty());
    ids
}

fn inset_rect2d(rect: &Rect2D, inset: f64) -> Rect2D {
    let clamped_x = inset.max(0.0).min(rect.width * 0.45);
    let clamped_y = inset.max(0.0).min(rect.height * 0.45);
    Rect2D::new(
        rect.x + clamped_x,
        rect.y + clamped_y,
        (rect.width - clamped_x * 2.0).max(0.0),
        (rect.height - clamped_y * 2.0).max(0.0),
    )
}

fn expand_rect2d(rect: &Rect2D, padding: f64) -> Rect2D {
    let p = padding.max(0.0);
    Rect2D::new(
        rect.x - p,
        rect.y - p,
        rect.width + p * 2.0,
        rect.height + p * 2.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::{
        overlay::MenuHandle,
        shared::ScopeHandle,
        state::{ControllableConfig, use_controllable_signal_config},
    };
    use crate::host::{
        ClockHost, HostTimerGuard, NOOP_HOST, OverlayPointerHost, OverlayPointerKind,
        next_host_lane_id,
    };

    struct TestClockHost {
        now: Cell<u64>,
        next_frames: RefCell<Vec<Rc<dyn Fn()>>>,
        #[allow(clippy::type_complexity)]
        timeouts: RefCell<Vec<(u64, Rc<dyn Fn()>)>>,
    }

    impl TestClockHost {
        fn new(initial_ms: u64) -> Self {
            Self {
                now: Cell::new(initial_ms),
                next_frames: RefCell::new(Vec::new()),
                timeouts: RefCell::new(Vec::new()),
            }
        }

        fn flush_next_frames(&self) {
            let frames = std::mem::take(&mut *self.next_frames.borrow_mut());
            for cb in frames {
                cb();
            }
        }

        fn pending_next_frame_count(&self) -> usize {
            self.next_frames.borrow().len()
        }
    }

    // SAFETY: unit tests run single-threaded on the test thread.
    unsafe impl Sync for TestClockHost {}
    unsafe impl Send for TestClockHost {}

    impl ClockHost for TestClockHost {
        fn local_today_ymd(&self) -> (i32, u8, u8) {
            (2026, 12, 21)
        }

        fn now_ms(&self) -> Option<u64> {
            Some(self.now.get())
        }

        fn set_timeout(&self, delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostTimerGuard> {
            self.timeouts.borrow_mut().push((delay_ms, on_fire));
            Some(HostTimerGuard::new(()))
        }

        fn schedule_next_frame(&self, on_fire: Rc<dyn Fn()>) -> Option<HostTimerGuard> {
            self.next_frames.borrow_mut().push(on_fire);
            Some(HostTimerGuard::new(()))
        }
    }

    struct RectPointerHost;

    impl OverlayPointerHost for RectPointerHost {
        fn element_rect(&self, id: &str) -> Option<Rect2D> {
            match id {
                "trig-1" => Some(Rect2D::new(0.0, 0.0, 100.0, 30.0)),
                "menu-content" => Some(Rect2D::new(0.0, 34.0, 180.0, 200.0)),
                _ => None,
            }
        }

        fn subscribe_pointer_move(
            &self,
            _on_move: Rc<dyn Fn(Point2D, OverlayPointerKind)>,
        ) -> Option<HostGuard> {
            Some(HostGuard::new(()))
        }
    }

    static RECT_POINTER_HOST: RectPointerHost = RectPointerHost;

    #[test]
    fn menu_root_context_data_instant_filters_trigger_change_when_closed() {
        let mut vdom = VirtualDom::new(|| {
            let open_ctl = use_controllable_signal_config(ControllableConfig::new(None, true));
            let rel = MenuRelationships::new(ScopeHandle::root("menu-core-instant"));
            let using_kb = use_signal(|| false);
            let root = MenuRootContext::new_with_host(
                MenuVariant::Menu,
                rel,
                open_ctl,
                None,
                true,
                Direction::Ltr,
                true,
                None,
                None,
                using_kb,
                NOOP_HOST,
                &NOOP_MENU_HOST,
            );
            root.set_instant_reason(Some(MenuPopupInstantReason::TriggerChange));
            assert_eq!(root.data_instant(), Some("trigger-change"));
            assert_eq!(
                root.resolved_instant_reason(),
                Some(MenuPopupInstantReason::TriggerChange)
            );

            open_ctl.set(false);
            assert_eq!(root.data_instant(), None);
            assert_eq!(root.resolved_instant_reason(), None);

            root.set_instant_reason(Some(MenuPopupInstantReason::Dismiss));
            assert_eq!(root.data_instant(), Some("dismiss"));
            rsx! {}
        });
        vdom.rebuild_in_place();
    }

    #[test]
    fn menu_detached_registry_isolates_lanes_fm_a2() {
        let mut vdom = VirtualDom::new(|| {
            let lane_a = next_host_lane_id();
            let lane_b = next_host_lane_id();
            let handle = MenuHandle::<()>::new().into_any();
            let open_a = use_controllable_signal_config(ControllableConfig::new(None, false));
            let open_b = use_controllable_signal_config(ControllableConfig::new(None, true));
            let kb = use_signal(|| false);
            let root_a = MenuRootContext::new_with_host(
                MenuVariant::Menu,
                MenuRelationships::new(ScopeHandle::root("lane-a")),
                open_a,
                None,
                true,
                Direction::Ltr,
                true,
                None,
                None,
                kb,
                NOOP_HOST,
                &NOOP_MENU_HOST,
            );
            let root_b = MenuRootContext::new_with_host(
                MenuVariant::Menu,
                MenuRelationships::new(ScopeHandle::root("lane-b")),
                open_b,
                None,
                true,
                Direction::Ltr,
                true,
                None,
                None,
                kb,
                NOOP_HOST,
                &NOOP_MENU_HOST,
            );

            register_detached_menu_runtime(lane_a, handle.clone(), "ra".into(), root_a);
            register_detached_menu_runtime(lane_b, handle.clone(), "rb".into(), root_b);

            let found_a = lookup_detached_menu_runtime(lane_a, &handle).expect("lane_a");
            let found_b = lookup_detached_menu_runtime(lane_b, &handle).expect("lane_b");
            assert!(!found_a.is_open());
            assert!(found_b.is_open());

            unregister_detached_menu_runtime(lane_a, &handle, "ra");
            assert!(lookup_detached_menu_runtime(lane_a, &handle).is_none());
            assert!(lookup_detached_menu_runtime(lane_b, &handle).is_some());
            unregister_detached_menu_runtime(lane_b, &handle, "rb");
            rsx! {}
        });
        vdom.rebuild_in_place();
    }

    #[test]
    fn menu_reconciles_0ms_close_deferral_and_inline_multi_trigger_switching() {
        let mut vdom = VirtualDom::new(|| {
            let clock = Box::leak(Box::new(TestClockHost::new(1_000)));
            let host = HostHandle::new(
                next_host_lane_id(),
                NOOP_HOST.focus(),
                clock,
                NOOP_HOST.announce(),
            )
            .with_overlay_pointer(&RECT_POINTER_HOST);
            let open_ctl = use_controllable_signal_config(ControllableConfig::new(None, false));
            let kb = use_signal(|| false);
            let root = MenuRootContext::new_with_host(
                MenuVariant::Menu,
                MenuRelationships::new(ScopeHandle::root("menu-hover-drift")),
                open_ctl,
                None,
                true,
                Direction::Ltr,
                true,
                None,
                None,
                kb,
                host,
                &NOOP_MENU_HOST,
            );
            root.register_inline_trigger("trig-1");
            root.register_inline_trigger("trig-2");

            // Hover-open trigger 1
            let open_count = Rc::new(Cell::new(0usize));
            let oc1 = Rc::clone(&open_count);
            let rt1 = root.clone();
            root.schedule_hover_open_core(Some("trig-1".into()), 0, 0, move || {
                oc1.set(oc1.get() + 1);
                rt1.activate_inline_trigger("trig-1");
                rt1.request_open_change(true);
            });
            assert!(root.is_open());
            assert!(root.is_opened_via_hover());
            assert_eq!(open_count.get(), 1);

            // Drift 3: hovering a DIFFERENT inline trigger switches even while open
            let oc2 = Rc::clone(&open_count);
            let rt2 = root.clone();
            root.schedule_hover_open_core(Some("trig-2".into()), 0, 0, move || {
                oc2.set(oc2.get() + 1);
                rt2.activate_inline_trigger("trig-2");
            });
            assert_eq!(open_count.get(), 2);
            assert!(root.is_opened_by_inline_trigger("trig-2"));

            // Drift 1: 0ms hover close defers 1 frame instead of closing synchronously
            let closed = Rc::new(Cell::new(false));
            let cl = Rc::clone(&closed);
            root.schedule_hover_close_core(0, move || {
                cl.set(true);
            });
            assert!(!closed.get(), "0ms close must defer to next frame");
            assert_eq!(clock.pending_next_frame_count(), 1);

            // Entering popup cancels the deferred 0ms close
            root.on_popup_hover_enter();
            clock.flush_next_frames();
            assert!(!closed.get(), "popup enter must cancel deferred 0ms close");

            // Drift 2: has_open_child_menu() vetoes hover leave
            let mut active_sub = root.root_surface.active_submenu_id;
            active_sub.set(Some("sub-1".into()));
            assert!(root.has_open_child_menu());
            let cl_veto = Rc::clone(&closed);
            root.on_trigger_hover_leave_core(
                "trig-1",
                Some(Point2D::new(150.0, 10.0)),
                0,
                move || {
                    cl_veto.set(true);
                },
            );
            clock.flush_next_frames();
            assert!(!closed.get(), "open child submenu must veto hover leave");

            rsx! {}
        });
        vdom.rebuild_in_place();
    }

    #[test]
    fn submenu_leaving_away_direction_and_typeahead_clock() {
        assert!(MenuSurfaceRuntime::is_pointer_leaving_away_from_submenu(
            PlacementSide::Right,
            -10.0,
            false
        ));
        assert!(!MenuSurfaceRuntime::is_pointer_leaving_away_from_submenu(
            PlacementSide::Right,
            10.0,
            false
        ));
        assert!(MenuSurfaceRuntime::is_pointer_leaving_away_from_submenu(
            PlacementSide::Left,
            10.0,
            false
        ));
        assert!(MenuSurfaceRuntime::is_pointer_leaving_away_from_submenu(
            PlacementSide::Right,
            10.0,
            true
        ));
    }
}
