use std::collections::BTreeMap;
use std::ops::Deref;
use std::rc::Rc;

use dioxus::prelude::*;
use oxidase::WatcherGuard;
use ui_sdk::carousel::{CarouselOptions, CarouselOrientation, CarouselTransition};

use monoxus_dom_foundation::foundation::{
    browser::{
        DocumentPointerStreamGuard, get_element_client_rect, start_document_pointer_stream,
        start_document_pointer_up_observer,
    },
    host::dom_host,
    shared::ScopeHandle,
};

pub use monoxus_core::carousel::{
    CarouselCoreApi, CarouselRuntimeState, use_carousel_autoplay_with_host,
    use_carousel_runtime_with_host,
};

#[derive(Clone, Default)]
struct CarouselDomRegistry {
    viewport_id: Option<String>,
    content_id: Option<String>,
    slide_dom_ids: BTreeMap<u64, (usize, String)>,
}

#[derive(Clone, Copy, Default)]
struct PointerDragState {
    origin: Option<(f64, f64)>,
    last: Option<(f64, f64)>,
}

struct DragGuards {
    move_guard: DocumentPointerStreamGuard,
    up_guard: Option<WatcherGuard>,
}

impl DragGuards {
    fn stop(mut self) {
        self.move_guard.stop();
        if let Some(guard) = self.up_guard.take() {
            guard.stop();
        }
    }
}

impl Drop for DragGuards {
    fn drop(&mut self) {
        self.move_guard.stop();
        if let Some(guard) = self.up_guard.take() {
            guard.stop();
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct CarouselApi {
    core: CarouselCoreApi,
    drag_guards: CopyValue<Option<DragGuards>>,
    dom_registry: CopyValue<CarouselDomRegistry>,
    pointer_drag: CopyValue<PointerDragState>,
    indicator_mounts: CopyValue<BTreeMap<usize, Rc<MountedData>>>,
    reduced_motion: CopyValue<bool>,
}

impl Deref for CarouselApi {
    type Target = CarouselCoreApi;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl CarouselApi {
    pub(crate) fn core(&self) -> CarouselCoreApi {
        self.core
    }

    /// Measures live viewport, track, and slide DOM rects and syncs them into
    /// [`CarouselState::set_layout`] when valid geometry is available and changed.
    ///
    /// Safe before mount or during SSR: returns `false` without mutating state when
    /// DOM rects are unavailable or non-positive.
    pub fn measure_layout(&self) -> bool {
        let (expected_count, default_vp_id, default_content_id, rels) =
            match self.core.state.try_peek() {
                Ok(guard) => {
                    if guard.state.is_disabled() {
                        return false;
                    }
                    let count = guard.state.slide_count();
                    if count == 0 {
                        return false;
                    }
                    (
                        count,
                        guard.relationships.viewport_id().to_owned(),
                        guard.relationships.content_id().to_owned(),
                        guard.relationships.clone(),
                    )
                }
                Err(_) => return false,
            };

        let (viewport_id, content_id, slide_ids) = match self.dom_registry.try_read() {
            Ok(reg) => {
                let vp_id = reg.viewport_id.clone().unwrap_or(default_vp_id);
                let ct_id = reg.content_id.clone().unwrap_or(default_content_id);
                let mut by_index: BTreeMap<usize, String> = BTreeMap::new();
                for &(idx, ref dom_id) in reg.slide_dom_ids.values() {
                    by_index.insert(idx, dom_id.clone());
                }
                let ids: Vec<String> = (0..expected_count)
                    .map(|i| by_index.remove(&i).unwrap_or_else(|| rels.slide_id(i)))
                    .collect();
                (vp_id, ct_id, ids)
            }
            Err(_) => return false,
        };

        let Some(track_rect) = get_element_client_rect(&content_id) else {
            return false;
        };
        let viewport_rect = get_element_client_rect(&viewport_id);

        let mut slide_rects = Vec::with_capacity(slide_ids.len());
        for sid in &slide_ids {
            let Some(rect) = get_element_client_rect(sid) else {
                return false;
            };
            slide_rects.push(rect);
        }

        self.core
            .commit_measured_layout(viewport_rect, track_rect, &slide_rects)
    }

    pub(crate) fn set_viewport_id(&self, id: Option<String>) {
        let mut reg = self.dom_registry;
        if let Ok(mut guard) = reg.try_write()
            && guard.viewport_id != id
        {
            guard.viewport_id = id;
        }
    }

    pub(crate) fn clear_viewport_id(&self, expected: &str) {
        let mut reg = self.dom_registry;
        if let Ok(mut guard) = reg.try_write()
            && guard.viewport_id.as_deref() == Some(expected)
        {
            guard.viewport_id = None;
        }
    }

    pub(crate) fn viewport_id(&self) -> String {
        if let Ok(reg) = self.dom_registry.try_read()
            && let Some(id) = &reg.viewport_id
        {
            return id.clone();
        }
        if let Ok(guard) = self.core.state.try_peek() {
            guard.relationships.viewport_id().to_owned()
        } else {
            String::new()
        }
    }

    pub(crate) fn set_content_id(&self, id: Option<String>) {
        let mut reg = self.dom_registry;
        if let Ok(mut guard) = reg.try_write()
            && guard.content_id != id
        {
            guard.content_id = id;
        }
    }

    pub(crate) fn clear_content_id(&self, expected: &str) {
        let mut reg = self.dom_registry;
        if let Ok(mut guard) = reg.try_write()
            && guard.content_id.as_deref() == Some(expected)
        {
            guard.content_id = None;
        }
    }

    pub(crate) fn register_slide_dom_id(&self, token: u64, index: usize, id: String) {
        if token == 0 {
            return;
        }
        let mut reg = self.dom_registry;
        if let Ok(mut guard) = reg.try_write() {
            let needs_update = guard
                .slide_dom_ids
                .get(&token)
                .is_none_or(|(cur_idx, cur_id)| *cur_idx != index || cur_id != &id);
            if needs_update {
                guard.slide_dom_ids.insert(token, (index, id));
            }
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn set_reduced_motion(&self, reduced: bool) {
        let mut slot = self.reduced_motion;
        if let Ok(mut guard) = slot.try_write() {
            *guard = reduced;
        }
        self.core.sync_reduced_motion(reduced);
    }

    pub(crate) fn register_indicator_mount(&self, index: usize, mounted: Rc<MountedData>) {
        let mut mounts = self.indicator_mounts;
        if let Ok(mut guard) = mounts.try_write() {
            guard.insert(index, mounted);
        }
    }

    pub(crate) fn unregister_indicator_mount(&self, index: usize) {
        let mut mounts = self.indicator_mounts;
        if let Ok(mut guard) = mounts.try_write() {
            guard.remove(&index);
        }
    }

    pub(crate) fn focus_indicator(&self, index: usize) {
        let mounted = self
            .indicator_mounts
            .try_read()
            .ok()
            .and_then(|mounts| mounts.get(&index).cloned());
        if let Some(mounted) = mounted {
            spawn(async move {
                let _ = mounted.set_focus(true).await;
            });
        } else {
            self.core.focus_indicator(index);
        }
    }

    pub(crate) fn unregister_slide(&self, token: u64) {
        if token == 0 {
            return;
        }
        let mut reg = self.dom_registry;
        if let Ok(mut guard) = reg.try_write() {
            guard.slide_dom_ids.remove(&token);
        }
        let _ = self.core.unregister_slide(token);
    }

    pub(crate) fn stop_drag_guards(&self) {
        let mut guards = self.drag_guards;
        if let Ok(mut slot) = guards.try_write()
            && let Some(active) = slot.take()
        {
            active.stop();
        }
    }

    pub(crate) fn begin_pointer_drag(&self, x: f64, y: f64) {
        let can_drag = self
            .core
            .state
            .try_peek()
            .is_ok_and(|guard| !guard.state.is_disabled() && guard.state.options().drag);
        if !can_drag {
            return;
        }
        let mut drag = self.pointer_drag;
        if let Ok(mut slot) = drag.try_write() {
            slot.origin = Some((x, y));
            slot.last = Some((x, y));
        }
        self.core.set_drag_offset_px(0.0);
        self.core.set_dragging(true);

        self.stop_drag_guards();
        let api_move = *self;
        let move_guard = start_document_pointer_stream(move |pt| {
            api_move.update_pointer_drag(pt.x, pt.y);
        });
        let api_up = *self;
        let up_guard = start_document_pointer_up_observer(move || {
            let _ = api_up.finish_pointer_drag_at_last();
        });
        let mut guards = self.drag_guards;
        if let Ok(mut slot) = guards.try_write() {
            *slot = Some(DragGuards {
                move_guard,
                up_guard: Some(up_guard),
            });
        }
    }

    pub(crate) fn update_pointer_drag(&self, x: f64, y: f64) {
        let origin = self.pointer_drag.try_read().ok().and_then(|d| d.origin);
        let Some((start_x, start_y)) = origin else {
            return;
        };

        let (disabled, orientation) = match self.core.state.try_peek() {
            Ok(guard) => (guard.state.is_disabled(), guard.state.orientation()),
            Err(_) => return,
        };
        if disabled {
            self.cancel_pointer_drag();
            return;
        }

        let mut drag = self.pointer_drag;
        if let Ok(mut slot) = drag.try_write() {
            slot.last = Some((x, y));
        }
        let delta = match orientation {
            CarouselOrientation::Horizontal => x - start_x,
            CarouselOrientation::Vertical => y - start_y,
        };
        if delta.is_finite() {
            self.core.set_drag_offset_px(delta);
        }
    }

    pub(crate) fn finish_pointer_drag_at_last(&self) -> CarouselTransition {
        let coords = self
            .pointer_drag
            .try_read()
            .ok()
            .and_then(|d| d.last.or(d.origin));
        if let Some((x, y)) = coords {
            self.end_pointer_drag(x, y)
        } else {
            self.stop_drag_guards();
            CarouselTransition::unchanged(self.core.peek_snapshot_values().0)
        }
    }

    pub(crate) fn end_pointer_drag(&self, x: f64, y: f64) -> CarouselTransition {
        self.stop_drag_guards();
        let origin = {
            let mut drag = self.pointer_drag;
            drag.try_write()
                .ok()
                .and_then(|mut slot| {
                    slot.last = None;
                    slot.origin.take()
                })
        };
        self.core.set_drag_offset_px(0.0);
        self.core.set_dragging(false);

        let Some((start_x, start_y)) = origin else {
            return CarouselTransition::unchanged(self.core.peek_snapshot_values().0);
        };

        self.core.dispatch_swipe_end(x - start_x, y - start_y)
    }

    pub(crate) fn cancel_pointer_drag(&self) {
        self.stop_drag_guards();
        let mut drag = self.pointer_drag;
        if let Ok(mut slot) = drag.try_write() {
            slot.origin = None;
            slot.last = None;
        }
        self.core.set_drag_offset_px(0.0);
        self.core.set_dragging(false);
    }
}

pub fn use_carousel_runtime(
    scope: ScopeHandle,
    options: CarouselOptions,
    manual_slide_count: Option<usize>,
    on_select: Option<EventHandler<usize>>,
) -> CarouselApi {
    let reduced_motion = use_hook(|| CopyValue::new(false));
    let current_reduced = reduced_motion.try_read().map(|r| *r).unwrap_or(false);
    let core = use_carousel_runtime_with_host(
        scope,
        options,
        manual_slide_count,
        on_select,
        current_reduced,
        dom_host(),
    );
    let drag_guards = use_hook(|| CopyValue::new(None::<DragGuards>));
    let dom_registry = use_hook(|| CopyValue::new(CarouselDomRegistry::default()));
    let pointer_drag = use_hook(|| CopyValue::new(PointerDragState::default()));
    let indicator_mounts = use_hook(|| CopyValue::new(BTreeMap::<usize, Rc<MountedData>>::new()));

    let api = CarouselApi {
        core,
        drag_guards,
        dom_registry,
        pointer_drag,
        indicator_mounts,
        reduced_motion,
    };

    if options.disabled {
        api.cancel_pointer_drag();
    }

    api
}

pub fn use_carousel() -> CarouselApi {
    use_context::<CarouselApi>()
}

pub fn try_use_carousel() -> Option<CarouselApi> {
    try_consume_context::<CarouselApi>()
}
