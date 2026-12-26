use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::foundation::shared::ScopeHandle;
use ui_sdk::resizable::{
    PanelSizes, ResizableDirection, ResizableGroupAttributes, ResizableHandleAttributes,
    ResizableHandleInteractionState, ResizableKeyIntent, ResizableLayoutChangeReason,
    ResizableOrientation, ResizablePanelAttributes, ResizableSize, ResizableState, fit_layout,
    initial_layout, load_saved_layout, pointer_delta_to_percent, resizable_storage_key,
    same_layout, same_size, save_layout_into,
};

pub use ui_sdk::resizable::{
    DEFAULT_RESIZABLE_CONTAINER_SIZE_PX, DEFAULT_RESIZABLE_REM_SIZE_PX, OptionalResizableSize,
};

use crate::foundation::state::{sync_signal, sync_signal_by};
use crate::host::HostGuard;

/// Persistence backend for `ResizablePanelGroup` `auto_save_id`.
pub trait ResizableStorage {
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&self, key: &str, value: &str);
}

/// No-op [`ResizableStorage`] backend used on SSR and native hosts when no custom storage is provided.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopResizableStorage;

impl ResizableStorage for NoopResizableStorage {
    fn get_item(&self, _key: &str) -> Option<String> {
        None
    }

    fn set_item(&self, _key: &str, _value: &str) {}
}

/// In-memory [`ResizableStorage`] backend useful for tests and custom state persistence.
#[derive(Clone, Debug, Default)]
pub struct MemoryResizableStorage {
    entries: Rc<RefCell<BTreeMap<String, String>>>,
}

impl MemoryResizableStorage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> BTreeMap<String, String> {
        self.entries.borrow().clone()
    }
}

impl ResizableStorage for MemoryResizableStorage {
    fn get_item(&self, key: &str) -> Option<String> {
        self.entries.borrow().get(key).cloned()
    }

    fn set_item(&self, key: &str, value: &str) {
        self.entries
            .borrow_mut()
            .insert(key.to_owned(), value.to_owned());
    }
}

/// Shared handle wrapping a [`ResizableStorage`] implementation for Dioxus props.
#[derive(Clone)]
pub struct ResizableStorageHandle(Rc<dyn ResizableStorage>);

impl ResizableStorageHandle {
    pub fn new<S: ResizableStorage + 'static>(storage: S) -> Self {
        Self(Rc::new(storage))
    }

    pub fn get_item(&self, key: &str) -> Option<String> {
        self.0.get_item(key)
    }

    pub fn set_item(&self, key: &str, value: &str) {
        self.0.set_item(key, value);
    }
}

impl PartialEq for ResizableStorageHandle {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone)]
pub struct RegisteredPanel {
    pub id: String,
    pub order: Option<usize>,
    pub mount_seq: u64,
    pub sizes: PanelSizes,
    pub on_collapse: Option<EventHandler<()>>,
    pub on_expand: Option<EventHandler<()>>,
    pub on_resize: Option<EventHandler<f64>>,
}

#[derive(Clone)]
pub struct RegisteredHandle {
    pub id: String,
    pub order: Option<usize>,
    pub mount_seq: u64,
    pub disabled: bool,
    pub on_dragging: Option<EventHandler<bool>>,
}

#[derive(Clone, Debug)]
struct ResizableDragOrigin {
    handle_index: usize,
    handle_id: String,
    start_x: f64,
    start_y: f64,
    pointer_id: Option<i32>,
}

/// Substrate-specific adapter for [`ResizableGroupContext`] geometry
/// measurement, default storage persistence, and active drag capture.
pub trait ResizableHostAdapter {
    fn measure_container_size_px(
        &self,
        group_id: &str,
        orientation: ResizableOrientation,
    ) -> Option<f64> {
        let _ = (group_id, orientation);
        None
    }

    fn measure_panel_size_px(
        &self,
        panel_id: &str,
        orientation: ResizableOrientation,
    ) -> Option<f64> {
        let _ = (panel_id, orientation);
        None
    }

    fn load_default_storage(&self, key: &str) -> Option<String> {
        let _ = key;
        None
    }

    fn save_default_storage(&self, key: &str, panel_ids: &[String], layout: &[f64]) {
        let _ = (key, panel_ids, layout);
    }

    fn start_drag_capture(
        &self,
        ctx: ResizableGroupContext,
        handle_id: &str,
        pointer_id: Option<i32>,
        is_touch: bool,
    ) -> Option<HostGuard> {
        let _ = (ctx, handle_id, pointer_id, is_touch);
        None
    }

    fn end_drag_capture(&self) {}
}

/// No-op [`ResizableHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopResizableHost;

impl ResizableHostAdapter for NoopResizableHost {}

pub static NOOP_RESIZABLE_HOST: NoopResizableHost = NoopResizableHost;

/// Shared reactive context provided by `ResizablePanelGroup`.
///
/// `panels` and `handles` are stored in [`CopyValue`] (never [`Signal`]) so
/// child callback updates never trigger dirty-write render loops; `handles_rev`
/// bumps only on handle membership or ordering changes.
#[derive(Clone, Copy)]
pub struct ResizableGroupContext {
    pub state: Signal<ResizableState>,
    panels: CopyValue<Vec<RegisteredPanel>>,
    handles: CopyValue<Vec<RegisteredHandle>>,
    handles_rev: Signal<u64>,
    group_id: Signal<String>,
    orientation: Signal<ResizableOrientation>,
    direction: Signal<ResizableDirection>,
    disabled: Signal<bool>,
    container_size_px: Signal<f64>,
    controlled_layout: Signal<Option<Vec<f64>>>,
    default_layout: Signal<Option<Vec<f64>>>,
    auto_save_id: CopyValue<Option<String>>,
    storage: CopyValue<Option<ResizableStorageHandle>>,
    initial_mount_settled: CopyValue<bool>,
    drag_origin: CopyValue<Option<ResizableDragOrigin>>,
    drag_guard: CopyValue<Option<HostGuard>>,
    on_layout_change: CopyValue<Option<EventHandler<Vec<f64>>>>,
    on_layout_commit: CopyValue<Option<EventHandler<Vec<f64>>>>,
    next_mount_seq: CopyValue<u64>,
    host: &'static dyn ResizableHostAdapter,
}

/// Returns the enclosing [`ResizableGroupContext`], panicking if called outside a
/// `ResizablePanelGroup`.
pub fn use_resizable_group_context() -> ResizableGroupContext {
    use_context::<ResizableGroupContext>()
}

/// Returns the enclosing [`ResizableGroupContext`] if rendered inside a
/// `ResizablePanelGroup`.
pub fn try_use_resizable_group_context() -> Option<ResizableGroupContext> {
    try_consume_context::<ResizableGroupContext>()
}

#[allow(clippy::too_many_arguments)]
pub fn use_resizable_group_runtime_with_host(
    scope: ScopeHandle,
    group_id: String,
    orientation: ResizableOrientation,
    direction: ResizableDirection,
    disabled: bool,
    step: f64,
    large_step: f64,
    layout: Option<Vec<f64>>,
    default_layout: Option<Vec<f64>>,
    auto_save_id: Option<String>,
    storage: Option<ResizableStorageHandle>,
    on_layout_change: Option<EventHandler<Vec<f64>>>,
    on_layout_commit: Option<EventHandler<Vec<f64>>>,
    host: &'static dyn ResizableHostAdapter,
) -> ResizableGroupContext {
    let mut state = use_signal(|| {
        ResizableState::from_sizes(
            scope,
            Vec::new(),
            Vec::new(),
            DEFAULT_RESIZABLE_CONTAINER_SIZE_PX,
            DEFAULT_RESIZABLE_REM_SIZE_PX,
        )
        .with_orientation(orientation)
        .with_direction(direction)
        .with_disabled(disabled)
        .with_step(step)
        .with_large_step(large_step)
    });
    let panels = use_hook(|| CopyValue::new(Vec::<RegisteredPanel>::new()));
    let handles = use_hook(|| CopyValue::new(Vec::<RegisteredHandle>::new()));
    let handles_rev = use_signal(|| 0u64);
    let mut group_id_sig = use_signal(|| group_id.clone());
    sync_signal(&mut group_id_sig, group_id);
    let mut orientation_sig = use_signal(|| orientation);
    sync_signal(&mut orientation_sig, orientation);
    let mut direction_sig = use_signal(|| direction);
    sync_signal(&mut direction_sig, direction);
    let mut disabled_sig = use_signal(|| disabled);
    sync_signal(&mut disabled_sig, disabled);
    let container_size_px = use_signal(|| DEFAULT_RESIZABLE_CONTAINER_SIZE_PX);
    let mut controlled_layout_sig = use_signal(|| layout.clone());
    sync_signal(&mut controlled_layout_sig, layout.clone());
    let mut default_layout_sig = use_signal(|| default_layout.clone());
    sync_signal(&mut default_layout_sig, default_layout);
    let mut auto_save_id_slot = use_hook(|| CopyValue::new(auto_save_id.clone()));
    if let Ok(mut slot) = auto_save_id_slot.try_write()
        && *slot != auto_save_id
    {
        *slot = auto_save_id;
    }
    let mut storage_slot = use_hook(|| CopyValue::new(storage.clone()));
    if let Ok(mut slot) = storage_slot.try_write()
        && *slot != storage
    {
        *slot = storage;
    }
    let initial_mount_settled = use_hook(|| CopyValue::new(false));
    let drag_origin = use_hook(|| CopyValue::new(Option::<ResizableDragOrigin>::None));
    let drag_guard = use_hook(|| CopyValue::new(Option::<HostGuard>::None));
    let mut on_layout_change_slot =
        use_hook(|| CopyValue::new(Option::<EventHandler<Vec<f64>>>::None));
    let mut on_layout_commit_slot =
        use_hook(|| CopyValue::new(Option::<EventHandler<Vec<f64>>>::None));
    let next_mount_seq = use_hook(|| CopyValue::new(1u64));

    if let Ok(mut w) = on_layout_change_slot.try_write() {
        *w = on_layout_change;
    }
    if let Ok(mut w) = on_layout_commit_slot.try_write() {
        *w = on_layout_commit;
    }

    let ctx = ResizableGroupContext {
        state,
        panels,
        handles,
        handles_rev,
        group_id: group_id_sig,
        orientation: orientation_sig,
        direction: direction_sig,
        disabled: disabled_sig,
        container_size_px,
        controlled_layout: controlled_layout_sig,
        default_layout: default_layout_sig,
        auto_save_id: auto_save_id_slot,
        storage: storage_slot,
        initial_mount_settled,
        drag_origin,
        drag_guard,
        on_layout_change: on_layout_change_slot,
        on_layout_commit: on_layout_commit_slot,
        next_mount_seq,
        host,
    };

    // Synchronize group-level config props into `ResizableState` without subscribing.
    let needs_config_sync = state.try_peek().is_ok_and(|s| {
        s.orientation() != orientation
            || s.direction() != direction
            || s.is_disabled() != disabled
            || !same_size(s.step(), step)
            || !same_size(s.large_step(), large_step)
    });
    if needs_config_sync && let Ok(mut s) = state.try_write() {
        s.set_orientation(orientation);
        s.set_direction(direction);
        s.set_disabled(disabled);
        s.set_step(step);
        s.set_large_step(large_step);
    }

    // If disabled mid-drag, abort active drag origin, release capture/observers, and fire `on_dragging(false)`.
    if disabled {
        ctx.clear_active_drag_if_present();
    }

    // Synchronize controlled layout when provided and panel count matches (tolerance-aware).
    if let Some(ref controlled) = layout {
        let should_sync = state.try_peek().is_ok_and(|s| {
            controlled.len() == s.constraints().len()
                && !same_layout(s.layout(), controlled.as_slice())
        });
        if should_sync && let Ok(mut s) = state.try_write() {
            let _ = s.set_layout(controlled, ResizableLayoutChangeReason::Imperative);
        }
    }

    use_effect(move || {
        let mut settled = initial_mount_settled;
        if settled.try_read().is_ok_and(|g| !*g)
            && let Ok(mut w) = settled.try_write()
        {
            *w = true;
        }
    });

    use_drop(move || {
        ctx.cleanup_drag_effects();
    });

    ctx
}

impl ResizableGroupContext {
    pub fn group_id(&self) -> String {
        self.group_id.read().clone()
    }

    pub fn orientation(&self) -> ResizableOrientation {
        *self.orientation.read()
    }

    pub fn direction(&self) -> ResizableDirection {
        *self.direction.read()
    }

    pub fn is_disabled(&self) -> bool {
        *self.disabled.read()
    }

    pub fn layout(&self) -> Vec<f64> {
        self.state.read().layout().to_vec()
    }

    pub fn container_size_px(&self) -> f64 {
        self.container_size_px
            .try_peek()
            .ok()
            .map(|v| *v)
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(DEFAULT_RESIZABLE_CONTAINER_SIZE_PX)
    }

    pub fn group_attrs(&self) -> ResizableGroupAttributes {
        self.state.read().group_attrs()
    }

    pub fn panel_index(&self, id: &str) -> Option<usize> {
        self.state.read().panel_index(id)
    }

    pub fn panel_size(&self, id: &str) -> Option<f64> {
        let state = self.state.read();
        let idx = state.panel_index(id)?;
        state.layout().get(idx).copied()
    }

    pub fn panel_attrs(&self, id: &str) -> Option<ResizablePanelAttributes> {
        let state = self.state.read();
        let idx = state.panel_index(id)?;
        state.panel_attrs(idx)
    }

    pub fn handle_index(&self, id: &str) -> Option<usize> {
        let _ = *self.handles_rev.read();
        self.handles
            .try_read()
            .ok()
            .and_then(|list| list.iter().position(|h| h.id == id))
    }

    pub fn handle_attrs(&self, id: &str) -> Option<ResizableHandleAttributes> {
        let idx = self.handle_index(id)?;
        self.state.read().handle_attrs(idx)
    }

    pub fn handle_interaction_state(&self, id: &str) -> ResizableHandleInteractionState {
        let Some(idx) = self.handle_index(id) else {
            return ResizableHandleInteractionState::Inactive;
        };
        self.state.read().handle_interaction_state(idx)
    }

    pub fn is_dragging(&self) -> bool {
        self.drag_origin.try_read().is_ok_and(|g| g.is_some())
    }

    pub fn active_drag_pointer_id(&self) -> Option<i32> {
        self.drag_origin
            .try_read()
            .ok()
            .and_then(|g| g.as_ref().and_then(|origin| origin.pointer_id))
    }

    fn controlled_layout_snapshot(&self) -> Option<Vec<f64>> {
        self.controlled_layout
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
    }

    fn is_controlled(&self) -> bool {
        self.controlled_layout
            .try_peek()
            .is_ok_and(|g| g.is_some())
    }

    fn resolved_storage_key(&self) -> Option<String> {
        self.auto_save_id
            .try_read()
            .ok()
            .and_then(|g| g.as_deref().map(resizable_storage_key))
    }

    fn custom_storage(&self) -> Option<ResizableStorageHandle> {
        self.storage.try_read().ok().and_then(|g| g.clone())
    }

    pub fn has_custom_storage(&self) -> bool {
        self.custom_storage().is_some()
    }

    fn read_storage_item(&self, key: &str) -> Option<String> {
        if let Some(storage) = self.custom_storage() {
            storage.get_item(key)
        } else {
            self.host.load_default_storage(key)
        }
    }

    pub fn apply_saved_raw_layout(&self, raw: &str) {
        if self.is_controlled() {
            return;
        }
        let panel_ids = self
            .state
            .try_peek()
            .map(|s| s.panel_ids().to_vec())
            .unwrap_or_default();
        let Some(saved) = load_saved_layout(raw, &panel_ids) else {
            return;
        };
        let mut state_sig = self.state;
        if let Ok(mut state) = state_sig.try_write() {
            let _ = state.set_layout(&saved, ResizableLayoutChangeReason::Imperative);
        }
    }

    fn persist_layout(&self, layout: &[f64]) {
        let Some(key) = self.resolved_storage_key() else {
            return;
        };
        let panel_ids = self
            .state
            .try_peek()
            .map(|s| s.panel_ids().to_vec())
            .unwrap_or_default();
        if panel_ids.is_empty() || panel_ids.len() != layout.len() {
            return;
        }
        if let Some(storage) = self.custom_storage() {
            let existing = storage.get_item(&key);
            let next_raw = save_layout_into(existing.as_deref(), &panel_ids, layout);
            storage.set_item(&key, &next_raw);
        } else {
            self.host.save_default_storage(&key, &panel_ids, layout);
        }
    }

    /// Sums the live host sizes of all registered panels along the active group axis.
    pub fn measure_panel_sum_px(&self) -> Option<f64> {
        let orientation = self
            .orientation
            .try_peek()
            .map(|o| *o)
            .unwrap_or(ResizableOrientation::Horizontal);
        let panel_ids: Vec<String> = self
            .state
            .try_peek()
            .map(|s| s.panel_ids().to_vec())
            .unwrap_or_default();
        if panel_ids.is_empty() {
            return None;
        }
        let mut total = 0.0;
        let mut measured_any = false;
        for id in &panel_ids {
            if let Some(axis) = self.host.measure_panel_size_px(id, orientation)
                && axis.is_finite()
                && axis > 0.0
            {
                total += axis;
                measured_any = true;
            }
        }
        (measured_any && total.is_finite() && total > 0.0).then_some(total)
    }

    fn measure_group_size_px(&self) -> Option<f64> {
        let orientation = self
            .orientation
            .try_peek()
            .map(|o| *o)
            .unwrap_or(ResizableOrientation::Horizontal);
        let gid = self.group_id.try_peek().ok()?.clone();
        let axis = self.host.measure_container_size_px(&gid, orientation)?;
        (axis.is_finite() && axis > 0.0).then_some(axis)
    }

    /// Re-measures container space along the group axis (`panel_sum -> container`)
    /// and feeds it into [`ResizableState::set_space`].
    pub fn remeasure_container_space(&self) {
        if let Some(space) = self
            .measure_panel_sum_px()
            .or_else(|| self.measure_group_size_px())
        {
            self.set_container_size_px(space);
        }
    }

    pub fn set_container_size_px(&self, size_px: f64) {
        if !size_px.is_finite() || size_px <= 0.0 {
            return;
        }
        let already_same_container = self
            .container_size_px
            .try_peek()
            .is_ok_and(|cur| same_size(*cur, size_px));
        let already_same_state = self
            .state
            .try_peek()
            .is_ok_and(|s| same_size(s.space(), size_px));
        if already_same_container && already_same_state {
            return;
        }
        let mut sig = self.container_size_px;
        sync_signal_by(&mut sig, size_px, |a, b| same_size(*a, *b));
        if already_same_state {
            return;
        }

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .map(|mut s| s.set_space(size_px, DEFAULT_RESIZABLE_REM_SIZE_PX))
            .unwrap_or(false);
        if changed {
            if let Some(controlled) = self.controlled_layout_snapshot() {
                let next = self
                    .state
                    .try_peek()
                    .map(|s| s.layout().to_vec())
                    .unwrap_or_default();
                if let Ok(mut s) = state_sig.try_write() {
                    let _ = s.set_layout(&controlled, ResizableLayoutChangeReason::Imperative);
                }
                if !same_layout(&controlled, &next) {
                    self.propose_layout_change(next);
                }
            } else {
                self.notify_layout_change(&prev_layout, &prev_collapsed);
            }
        }
    }

    pub fn allocate_mount_seq(&self) -> u64 {
        let mut seq = self.next_mount_seq;
        seq.try_write()
            .map(|mut g| {
                let current = *g;
                *g = current.saturating_add(1);
                current
            })
            .unwrap_or(1)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn register_panel(
        &self,
        id: String,
        order: Option<usize>,
        mount_seq: u64,
        sizes: PanelSizes,
        on_collapse: Option<EventHandler<()>>,
        on_expand: Option<EventHandler<()>>,
        on_resize: Option<EventHandler<f64>>,
    ) {
        let mut panels_slot = self.panels;
        let changed = if let Ok(mut list) = panels_slot.try_write() {
            if let Some(existing) = list.iter_mut().find(|p| p.id == id) {
                let structural_change = existing.order != order || existing.sizes != sizes;
                existing.order = order;
                existing.sizes = sizes;
                existing.on_collapse = on_collapse;
                existing.on_expand = on_expand;
                existing.on_resize = on_resize;
                structural_change
            } else {
                list.push(RegisteredPanel {
                    id,
                    order,
                    mount_seq,
                    sizes,
                    on_collapse,
                    on_expand,
                    on_resize,
                });
                true
            }
        } else {
            false
        };

        if changed {
            self.sync_panels_to_state();
        }
    }

    pub fn unregister_panel(&self, id: &str) {
        let mut panels_slot = self.panels;
        let removed = if let Ok(mut list) = panels_slot.try_write() {
            let before = list.len();
            list.retain(|p| p.id != id);
            list.len() != before
        } else {
            false
        };
        if removed {
            self.sync_panels_to_state();
        }
    }

    fn sync_panels_to_state(&self) {
        let mut sorted = match self.panels.try_read() {
            Ok(list) => list.clone(),
            Err(_) => return,
        };
        sorted.sort_by_key(|p| (p.order.unwrap_or(usize::MAX), p.mount_seq));

        let panel_ids: Vec<String> = sorted.iter().map(|p| p.id.clone()).collect();
        let panel_sizes: Vec<PanelSizes> = sorted.iter().map(|p| p.sizes).collect();
        let space = self.container_size_px();
        let controlled = self.controlled_layout_snapshot();
        let default_layout = self.default_layout.try_peek().ok().and_then(|g| g.clone());
        let saved_layout = self
            .resolved_storage_key()
            .and_then(|key| self.read_storage_item(&key))
            .and_then(|raw| load_saved_layout(&raw, &panel_ids));

        let is_initial_mount = !self
            .initial_mount_settled
            .try_read()
            .map(|g| *g)
            .unwrap_or(false);

        let mut state_sig = self.state;
        let drag_invalidated = if let Ok(mut state) = state_sig.try_write() {
            let had_drag = state.is_dragging();
            let _ = state.set_panels_with_sizes(
                panel_ids,
                panel_sizes,
                space,
                DEFAULT_RESIZABLE_REM_SIZE_PX,
                saved_layout.as_deref(),
                default_layout.as_deref(),
                controlled.as_deref(),
            );

            // During the initial synchronous child registration pass (Panel 1 -> Panel 2 -> ...),
            // avoid `carry_layout` overriding `default_layout` or per-panel `default_size`.
            if is_initial_mount && controlled.is_none() && saved_layout.is_none() {
                if let Some(ref dl) = default_layout
                    && dl.len() == state.constraints().len()
                    && dl.iter().all(|v| v.is_finite())
                {
                    let _ = state.set_layout(dl, ResizableLayoutChangeReason::Imperative);
                } else {
                    let init = initial_layout(state.constraints());
                    let _ = state.set_layout(&init, ResizableLayoutChangeReason::Imperative);
                }
            }

            // Re-apply locked handle flags after panel count updates.
            if let Ok(handles) = self.handles.try_read() {
                for (idx, h) in handles.iter().enumerate() {
                    state.set_handle_disabled(idx, h.disabled);
                }
            }
            had_drag && !state.is_dragging()
        } else {
            false
        };

        if drag_invalidated {
            self.clear_active_drag_if_present();
        }
    }

    pub fn register_handle(
        &self,
        id: String,
        order: Option<usize>,
        mount_seq: u64,
        disabled: bool,
        on_dragging: Option<EventHandler<bool>>,
    ) {
        let mut handles_slot = self.handles;
        let (ordered_flags, membership_or_order_changed): (Vec<bool>, bool) =
            if let Ok(mut list) = handles_slot.try_write() {
                let mut changed = false;
                if let Some(existing) = list.iter_mut().find(|h| h.id == id) {
                    let order_changed = existing.order != order;
                    existing.order = order;
                    existing.disabled = disabled;
                    existing.on_dragging = on_dragging;
                    if order_changed {
                        list.sort_by_key(|h| (h.order.unwrap_or(usize::MAX), h.mount_seq));
                        changed = true;
                    }
                } else {
                    list.push(RegisteredHandle {
                        id,
                        order,
                        mount_seq,
                        disabled,
                        on_dragging,
                    });
                    list.sort_by_key(|h| (h.order.unwrap_or(usize::MAX), h.mount_seq));
                    changed = true;
                }
                (list.iter().map(|h| h.disabled).collect(), changed)
            } else {
                return;
            };

        if membership_or_order_changed {
            let mut rev = self.handles_rev;
            if let Ok(mut w) = rev.try_write() {
                *w = w.wrapping_add(1);
            }
        }

        let needs_handle_sync = self.state.try_peek().is_ok_and(|s| {
            let count = s.handle_count().min(ordered_flags.len());
            (0..count).any(|idx| s.is_handle_disabled(idx) != ordered_flags[idx])
        });
        let drag_ended = if needs_handle_sync {
            let mut state_sig = self.state;
            if let Ok(mut state) = state_sig.try_write() {
                let had_drag = state.is_dragging();
                for (idx, is_disabled) in ordered_flags.into_iter().enumerate() {
                    state.set_handle_disabled(idx, is_disabled);
                }
                had_drag && !state.is_dragging()
            } else {
                false
            }
        } else {
            false
        };

        if drag_ended {
            self.clear_active_drag_if_present();
        }
    }

    pub fn unregister_handle(&self, id: &str) {
        let was_active_drag = self
            .drag_origin
            .try_read()
            .ok()
            .and_then(|g| g.as_ref().map(|o| o.handle_id == id))
            .unwrap_or(false);

        if was_active_drag {
            let mut state_sig = self.state;
            if let Ok(mut state) = state_sig.try_write() {
                let _ = state.end_drag();
            }
            self.clear_active_drag_if_present();
        }

        let mut handles_slot = self.handles;
        let mut new_active_handle_index: Option<usize> = None;
        let remaining_flags: Option<Vec<bool>> = if let Ok(mut list) = handles_slot.try_write() {
            let before = list.len();
            list.retain(|h| h.id != id);
            if !was_active_drag
                && let Ok(origin_guard) = self.drag_origin.try_read()
                && let Some(origin) = origin_guard.as_ref()
            {
                new_active_handle_index = list.iter().position(|h| h.id == origin.handle_id);
            }
            (list.len() != before).then(|| list.iter().map(|h| h.disabled).collect())
        } else {
            None
        };

        if let Some(new_idx) = new_active_handle_index {
            let mut origin_slot = self.drag_origin;
            if let Ok(mut guard) = origin_slot.try_write()
                && let Some(origin) = guard.as_mut()
            {
                origin.handle_index = new_idx;
            }
        }

        if let Some(flags) = remaining_flags {
            let mut rev = self.handles_rev;
            if let Ok(mut w) = rev.try_write() {
                *w = w.wrapping_add(1);
            }
            let mut state_sig = self.state;
            if let Ok(mut state) = state_sig.try_write() {
                for (idx, is_disabled) in flags.into_iter().enumerate() {
                    state.set_handle_disabled(idx, is_disabled);
                }
            }
        }
    }

    fn effective_container_size(&self) -> f64 {
        self.measure_panel_sum_px()
            .or_else(|| self.measure_group_size_px())
            .unwrap_or_else(|| self.container_size_px())
    }

    fn snapshot_collapsed(&self) -> Vec<bool> {
        self.state
            .try_peek()
            .map(|s| {
                (0..s.layout().len())
                    .map(|idx| s.is_panel_collapsed(idx))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn propose_layout_change(&self, proposed: Vec<f64>) {
        if let Some(cb) = self.on_layout_change.try_read().ok().and_then(|g| *g) {
            cb.call(proposed);
        }
    }

    fn notify_layout_change(&self, prev_layout: &[f64], prev_collapsed: &[bool]) {
        let (next_layout, next_collapsed, panel_ids) = match self.state.try_peek() {
            Ok(s) => {
                let layout = s.layout().to_vec();
                let collapsed: Vec<bool> = (0..layout.len())
                    .map(|idx| s.is_panel_collapsed(idx))
                    .collect();
                let ids = s.panel_ids().to_vec();
                (layout, collapsed, ids)
            }
            Err(_) => return,
        };

        if let Some(cb) = self.on_layout_change.try_read().ok().and_then(|g| *g) {
            cb.call(next_layout.clone());
        }

        if let Ok(panels) = self.panels.try_read() {
            for (idx, panel_id) in panel_ids.iter().enumerate() {
                let Some(panel) = panels.iter().find(|p| &p.id == panel_id) else {
                    continue;
                };
                if let Some(&next_size) = next_layout.get(idx) {
                    let prev_size = prev_layout.get(idx).copied().unwrap_or(next_size);
                    if !same_size(next_size, prev_size)
                        && let Some(on_resize) = panel.on_resize
                    {
                        on_resize.call(next_size);
                    }
                }
                let was_collapsed = prev_collapsed.get(idx).copied().unwrap_or(false);
                let is_now_collapsed = next_collapsed.get(idx).copied().unwrap_or(false);
                if !was_collapsed && is_now_collapsed {
                    if let Some(on_collapse) = panel.on_collapse {
                        on_collapse.call(());
                    }
                } else if was_collapsed
                    && !is_now_collapsed
                    && let Some(on_expand) = panel.on_expand
                {
                    on_expand.call(());
                }
            }
        }
    }

    fn notify_layout_commit(&self) {
        if let Ok(s) = self.state.try_peek() {
            let layout = s.layout().to_vec();
            self.persist_layout(&layout);
            if let Some(cb) = self.on_layout_commit.try_read().ok().and_then(|g| *g) {
                cb.call(layout);
            }
        }
    }

    fn notify_handle_dragging(&self, handle_id: &str, dragging: bool) {
        if let Ok(handles) = self.handles.try_read()
            && let Some(handle) = handles.iter().find(|h| h.id == handle_id)
            && let Some(cb) = handle.on_dragging
        {
            cb.call(dragging);
        }
    }

    pub fn cleanup_drag_effects(&self) {
        let mut guard_slot = self.drag_guard;
        let guard = guard_slot.try_write().ok().and_then(|mut g| g.take());
        drop(guard);
        self.host.end_drag_capture();
    }

    fn clear_active_drag_if_present(&self) {
        let mut origin_slot = self.drag_origin;
        let taken = origin_slot.try_write().ok().and_then(|mut g| g.take());
        if let Some(origin) = taken {
            self.cleanup_drag_effects();
            self.notify_handle_dragging(&origin.handle_id, false);
        }
    }

    pub fn set_hovering_handle(&self, handle_id: &str, hovering: bool) {
        let idx = self
            .handles
            .try_read()
            .ok()
            .and_then(|list| list.iter().position(|h| h.id == handle_id));
        let desired = if hovering {
            idx
        } else if idx.is_none()
            || self
                .state
                .try_peek()
                .ok()
                .and_then(|s| s.hovering_handle())
                == idx
        {
            None
        } else {
            return;
        };
        if self
            .state
            .try_peek()
            .is_ok_and(|s| s.hovering_handle() == desired)
        {
            return;
        }
        let mut state_sig = self.state;
        if let Ok(mut state) = state_sig.try_write() {
            state.set_hovering_handle(desired);
        }
    }

    pub fn start_drag(
        &self,
        handle_id: &str,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
    ) -> bool {
        self.start_drag_with_touch(handle_id, client_x, client_y, pointer_id, false)
    }

    pub fn start_drag_with_touch(
        &self,
        handle_id: &str,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
        is_touch: bool,
    ) -> bool {
        let Some(handle_index) = self
            .handles
            .try_read()
            .ok()
            .and_then(|list| list.iter().position(|h| h.id == handle_id))
        else {
            return false;
        };

        let mut state_sig = self.state;
        let started = state_sig
            .try_write()
            .map(|mut s| s.start_drag(handle_index))
            .unwrap_or(false);
        if !started {
            return false;
        }

        let mut origin_slot = self.drag_origin;
        let _ = origin_slot.try_write().map(|mut slot| {
            *slot = Some(ResizableDragOrigin {
                handle_index,
                handle_id: handle_id.to_owned(),
                start_x: client_x,
                start_y: client_y,
                pointer_id,
            });
        });

        self.cleanup_drag_effects();
        let next_guard = self
            .host
            .start_drag_capture(*self, handle_id, pointer_id, is_touch);
        let mut guard_slot = self.drag_guard;
        if let Ok(mut slot) = guard_slot.try_write() {
            *slot = next_guard;
        }

        self.notify_handle_dragging(handle_id, true);
        true
    }

    pub fn update_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) {
        let Some(origin) = self
            .drag_origin
            .try_read()
            .ok()
            .and_then(|g| g.clone())
        else {
            return;
        };
        if let (Some(expected), Some(actual)) = (origin.pointer_id, pointer_id)
            && expected != actual
        {
            return;
        }

        let orientation = self
            .orientation
            .try_peek()
            .map(|o| *o)
            .unwrap_or(ResizableOrientation::Horizontal);
        let direction = self
            .direction
            .try_peek()
            .map(|d| *d)
            .unwrap_or(ResizableDirection::Ltr);
        let container_size = self.effective_container_size();

        let raw_delta_px = match orientation {
            ResizableOrientation::Horizontal => client_x - origin.start_x,
            ResizableOrientation::Vertical => client_y - origin.start_y,
        };
        let delta_percent =
            pointer_delta_to_percent(raw_delta_px, orientation, direction, container_size);

        if self.is_controlled() {
            let proposed = self
                .state
                .try_peek()
                .ok()
                .and_then(|s| s.preview_drag_by(delta_percent));
            if let Some(next) = proposed {
                self.propose_layout_change(next);
            }
            return;
        }

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .map(|mut s| s.drag_by(delta_percent))
            .unwrap_or(false);
        if changed {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
        }
    }

    pub fn end_drag(&self, pointer_id: Option<i32>) {
        let Some(origin) = self
            .drag_origin
            .try_read()
            .ok()
            .and_then(|g| g.clone())
        else {
            return;
        };
        if let (Some(expected), Some(actual)) = (origin.pointer_id, pointer_id)
            && expected != actual
        {
            return;
        }
        let mut origin_slot = self.drag_origin;
        let _ = origin_slot.try_write().map(|mut slot| *slot = None);
        self.cleanup_drag_effects();

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .map(|mut s| s.end_drag())
            .unwrap_or(false);

        let post_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();

        self.notify_handle_dragging(&origin.handle_id, false);

        if let Some(controlled) = self.controlled_layout_snapshot() {
            if !same_layout(&controlled, &post_layout) {
                if let Ok(mut s) = state_sig.try_write() {
                    let _ = s.set_layout(&controlled, ResizableLayoutChangeReason::Imperative);
                }
                self.propose_layout_change(post_layout);
            }
            if changed {
                self.notify_layout_commit();
            }
            return;
        }

        if !same_layout(&prev_layout, &post_layout) {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
        }
        if changed {
            self.notify_layout_commit();
        }
    }

    pub fn cancel_drag_for_pointer(&self, pointer_id: Option<i32>) {
        let Some(origin) = self
            .drag_origin
            .try_read()
            .ok()
            .and_then(|g| g.clone())
        else {
            return;
        };
        if let (Some(expected), Some(actual)) = (origin.pointer_id, pointer_id)
            && expected != actual
        {
            return;
        }
        self.cancel_drag();
    }

    pub fn cancel_drag(&self) {
        let mut drag_origin = self.drag_origin;
        let Some(origin) = drag_origin.try_write().ok().and_then(|mut g| g.take()) else {
            return;
        };
        self.cleanup_drag_effects();

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        if self.is_controlled() {
            let restored = self.state.try_peek().ok().and_then(|s| {
                s.active_drag()
                    .map(|d| fit_layout(&d.base_layout, s.constraints()))
            });
            let mut state_sig = self.state;
            let _ = state_sig.try_write().map(|mut s| s.end_drag());
            self.notify_handle_dragging(&origin.handle_id, false);
            if let Some(restored_layout) = restored
                && !same_layout(&prev_layout, &restored_layout)
            {
                self.propose_layout_change(restored_layout);
            }
            return;
        }

        let mut state_sig = self.state;
        let restored = state_sig
            .try_write()
            .ok()
            .and_then(|mut s| s.cancel_drag());
        self.notify_handle_dragging(&origin.handle_id, false);
        if let Some(restored_layout) = restored
            && !same_layout(&prev_layout, &restored_layout)
        {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
        }
    }

    pub fn toggle_handle(&self, handle_id: &str) -> bool {
        let Some(handle_index) = self
            .handles
            .try_read()
            .ok()
            .and_then(|list| list.iter().position(|h| h.id == handle_id))
        else {
            return false;
        };

        if self.is_controlled() {
            let proposed = self.state.try_peek().ok().and_then(|s| {
                s.preview_handle_key(handle_index, ResizableKeyIntent::Enter, false)
            });
            if let Some((next, _)) = proposed {
                self.propose_layout_change(next);
                return true;
            }
            return false;
        }

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .map(|mut s| s.toggle_handle(handle_index))
            .unwrap_or(false);
        if changed {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
            self.notify_layout_commit();
        }
        changed
    }

    pub fn handle_keydown(
        &self,
        handle_id: &str,
        intent: ResizableKeyIntent,
        shift_key: bool,
    ) -> bool {
        let Some(handle_index) = self
            .handles
            .try_read()
            .ok()
            .and_then(|list| list.iter().position(|h| h.id == handle_id))
        else {
            return false;
        };

        if intent == ResizableKeyIntent::Escape && self.is_dragging() {
            self.cancel_drag();
            return true;
        }

        if self.is_controlled() {
            let proposed = self
                .state
                .try_peek()
                .ok()
                .and_then(|s| s.preview_handle_key(handle_index, intent, shift_key));
            if let Some((next, _)) = proposed {
                self.propose_layout_change(next);
                return true;
            }
            return false;
        }

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let reason = state_sig
            .try_write()
            .ok()
            .and_then(|mut s| s.handle_key(handle_index, intent, shift_key));
        if let Some(reason) = reason {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
            if reason != ResizableLayoutChangeReason::Drag {
                self.notify_layout_commit();
            }
            true
        } else {
            false
        }
    }

    pub fn apply_imperative_layout(&self, layout: &[f64]) -> bool {
        if self.is_controlled() {
            let proposed = self.state.try_peek().ok().and_then(|s| {
                if layout.len() != s.constraints().len() {
                    return None;
                }
                let fitted = fit_layout(layout, s.constraints());
                (!same_layout(s.layout(), &fitted)).then_some(fitted)
            });
            if let Some(next) = proposed {
                self.propose_layout_change(next);
                return true;
            }
            return false;
        }

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .map(|mut s| s.set_layout(layout, ResizableLayoutChangeReason::Imperative))
            .unwrap_or(false);
        if changed {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
            self.notify_layout_commit();
        }
        changed
    }

    pub fn resize_panel_by_id(&self, panel_id: &str, size: ResizableSize) -> bool {
        if self.is_controlled() {
            let proposed = self.state.try_peek().ok().and_then(|s| {
                let idx = s.panel_index(panel_id)?;
                let target_pct = size.to_percent(s.space(), s.rem_size())?;
                s.preview_resize_panel(idx, target_pct)
            });
            if let Some(next) = proposed {
                self.propose_layout_change(next);
                return true;
            }
            return false;
        }

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .ok()
            .and_then(|mut s| s.resize_panel_by_id(panel_id, size))
            .is_some();
        if changed {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
            self.notify_layout_commit();
        }
        changed
    }

    pub fn collapse_panel_by_id(&self, panel_id: &str) -> bool {
        if self.is_controlled() {
            let proposed = self.state.try_peek().ok().and_then(|s| {
                let idx = s.panel_index(panel_id)?;
                let panel = *s.constraints().get(idx)?;
                if !panel.collapsible || s.is_panel_collapsed(idx) {
                    return None;
                }
                s.preview_resize_panel(idx, panel.collapsed)
            });
            if let Some(next) = proposed {
                self.propose_layout_change(next);
                return true;
            }
            return false;
        }

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .map(|mut s| s.collapse_panel_by_id(panel_id, ResizableLayoutChangeReason::Collapse))
            .unwrap_or(false);
        if changed {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
            self.notify_layout_commit();
        }
        changed
    }

    pub fn expand_panel_by_id(&self, panel_id: &str) -> bool {
        if self.is_controlled() {
            let proposed = self.state.try_peek().ok().and_then(|s| {
                let idx = s.panel_index(panel_id)?;
                let panel = *s.constraints().get(idx)?;
                if !s.is_panel_collapsed(idx) {
                    return None;
                }
                let remembered = s.expanded_sizes().get(panel_id).copied();
                let target = remembered
                    .or(panel.initial)
                    .unwrap_or(panel.min)
                    .max(panel.min);
                s.preview_resize_panel(idx, target)
            });
            if let Some(next) = proposed {
                self.propose_layout_change(next);
                return true;
            }
            return false;
        }

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .map(|mut s| s.expand_panel_by_id(panel_id, ResizableLayoutChangeReason::Collapse))
            .unwrap_or(false);
        if changed {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
            self.notify_layout_commit();
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui_sdk::foundation::shared::ScopeHandle;
    use ui_sdk::resizable::{
        PanelSizes, ResizableDirection, ResizableOrientation, ResizableSize, same_layout,
    };

    use super::{
        NOOP_RESIZABLE_HOST, ResizableGroupContext, use_resizable_group_runtime_with_host,
    };

    #[test]
    fn resizable_reconciles_finiteness_hover_guard_mid_drag_unregister_and_controlled_rollback() {
        let proposed: Rc<RefCell<Vec<Vec<f64>>>> = Rc::new(RefCell::new(Vec::new()));
        let h1_events: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
        let h2_events: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));

        // 1. Non-finite default_layout falls back to initial_layout; hover guard & mid-drag unregister
        #[component]
        fn UncontrolledHarness(
            h1_events: Rc<RefCell<Vec<bool>>>,
            h2_events: Rc<RefCell<Vec<bool>>>,
        ) -> Element {
            let ctx = use_resizable_group_runtime_with_host(
                ScopeHandle::root("res-1"),
                "grp-1".to_owned(),
                ResizableOrientation::Horizontal,
                ResizableDirection::Ltr,
                false,
                1.0,
                10.0,
                None,
                Some(vec![f64::NAN, 50.0]),
                None,
                None,
                None,
                None,
                &NOOP_RESIZABLE_HOST,
            );

            ctx.register_panel("p1".into(), Some(0), 1, PanelSizes::new(), None, None, None);
            ctx.register_panel("p2".into(), Some(1), 2, PanelSizes::new(), None, None, None);
            ctx.register_panel("p3".into(), Some(2), 3, PanelSizes::new(), None, None, None);

            // Non-finite default_layout ignored -> equal 3-way split (~33.33% each)
            let layout = ctx.layout();
            assert!(layout.iter().all(|v| v.is_finite()));
            assert_eq!(layout.len(), 3);

            let h1_log = Rc::clone(&h1_events);
            let on_dragging_h1 = EventHandler::new(move |d| h1_log.borrow_mut().push(d));
            let h2_log = Rc::clone(&h2_events);
            let on_dragging_h2 = EventHandler::new(move |d| h2_log.borrow_mut().push(d));
            ctx.register_handle("h1".into(), Some(0), 1, false, Some(on_dragging_h1));
            ctx.register_handle("h2".into(), Some(1), 2, false, Some(on_dragging_h2));

            // Hover owner guard: leaving h2 while h1 is hovered must NOT clear h1 hover
            ctx.set_hovering_handle("h1", true);
            assert_eq!(ctx.state.peek().hovering_handle(), Some(0));
            ctx.set_hovering_handle("h2", false);
            assert_eq!(ctx.state.peek().hovering_handle(), Some(0));
            ctx.set_hovering_handle("h1", false);
            assert_eq!(ctx.state.peek().hovering_handle(), None);

            // Mid-drag unregister cleans up drag state and fires on_dragging(false) on h1 only
            assert!(ctx.start_drag("h1", 100.0, 0.0, Some(1)));
            assert!(ctx.is_dragging());
            ctx.unregister_handle("h1");
            assert!(!ctx.is_dragging());
            assert!(!ctx.state.peek().is_dragging());

            // Public imperative layout API works
            assert!(ctx.apply_imperative_layout(&[20.0, 30.0, 50.0]));
            assert!(same_layout(&ctx.layout(), &[20.0, 30.0, 50.0]));

            rsx! { div {} }
        }

        let mut dom1 = VirtualDom::new_with_props(
            UncontrolledHarness,
            UncontrolledHarnessProps {
                h1_events: Rc::clone(&h1_events),
                h2_events: Rc::clone(&h2_events),
            },
        );
        dom1.rebuild_in_place();
        assert_eq!(*h1_events.borrow(), vec![true, false]);
        assert!(h2_events.borrow().is_empty());

        // 2. Controlled end_drag rollback when constraints tighten mid-drag
        #[component]
        fn ControlledHarness(proposed: Rc<RefCell<Vec<Vec<f64>>>>) -> Element {
            let prop_log = Rc::clone(&proposed);
            let on_change = EventHandler::new(move |next: Vec<f64>| {
                prop_log.borrow_mut().push(next);
            });
            let ctx: ResizableGroupContext = use_resizable_group_runtime_with_host(
                ScopeHandle::root("res-2"),
                "grp-2".to_owned(),
                ResizableOrientation::Horizontal,
                ResizableDirection::Ltr,
                false,
                1.0,
                10.0,
                Some(vec![20.0, 80.0]),
                None,
                None,
                None,
                Some(on_change),
                None,
                &NOOP_RESIZABLE_HOST,
            );
            ctx.register_panel(
                "p1".into(),
                Some(0),
                1,
                PanelSizes::new().with_min_size(ResizableSize::Percent(10.0)),
                None,
                None,
                None,
            );
            ctx.register_panel("p2".into(), Some(1), 2, PanelSizes::new(), None, None, None);
            ctx.register_handle("h1".into(), Some(0), 1, false, None);

            assert!(ctx.start_drag("h1", 200.0, 0.0, Some(1)));
            // Tighten min_size to 30% while dragging (deferred refit until end_drag)
            ctx.register_panel(
                "p1".into(),
                Some(0),
                1,
                PanelSizes::new().with_min_size(ResizableSize::Percent(30.0)),
                None,
                None,
                None,
            );
            ctx.end_drag(Some(1));

            // Controlled layout must be rolled back (fitted to [30, 70] vs controlled [20, 80])
            // and the snapped layout proposed via on_layout_change.
            assert!(!ctx.is_dragging());
            rsx! { div {} }
        }

        let mut dom2 = VirtualDom::new_with_props(
            ControlledHarness,
            ControlledHarnessProps {
                proposed: Rc::clone(&proposed),
            },
        );
        dom2.rebuild_in_place();
        assert!(
            proposed
                .borrow()
                .iter()
                .any(|l| same_layout(l, &[30.0, 70.0])),
            "controlled end_drag must propose snapped layout [30, 70], got {:?}",
            proposed.borrow()
        );
    }
}
