use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use oxidase::WatcherGuard;
use ui_sdk::carousel::{
    CarouselAction, CarouselChangeReason, CarouselContentAttrs, CarouselIndicatorAttrs,
    CarouselIndicatorGroupAttrs, CarouselItemAttrs, CarouselKeyIntent, CarouselOptions,
    CarouselOrientation, CarouselPauseCause, CarouselPlayToggleAttrs, CarouselPlayingChangeReason,
    CarouselRelationships, CarouselRootAttrs, CarouselSlideBox, CarouselState, CarouselStepAttrs,
    CarouselTransition, CarouselViewportAttrs,
};
use ui_sdk::kernel::{KeyModifiers, NavKey};

use monoxus_dom_foundation::foundation::{
    browser::{
        DocumentPointerStreamGuard, FocusOptions, focus_element_sync_or_defer,
        get_element_client_rect, start_document_pointer_stream, start_document_pointer_up_observer,
    },
    overlay::Rect2D,
    shared::{Direction, ScopeHandle},
};

/// Minimum pointer displacement along the carousel axis (in CSS pixels)
/// required to trigger a swipe step on pointer release.
const SWIPE_THRESHOLD_PX: f64 = 30.0;

/// Tolerance (in CSS pixels) used to skip redundant `set_layout` writes when
/// repeated ResizeObserver or post-frame probes report identical geometry.
const LAYOUT_MEASURE_EPS_PX: f64 = 0.1;

#[derive(Clone, Default)]
struct CarouselDomRegistry {
    viewport_id: Option<String>,
    content_id: Option<String>,
    slide_dom_ids: BTreeMap<u64, (usize, String)>,
}

fn layout_matches(
    state: &CarouselState,
    slide_boxes: &[CarouselSlideBox],
    viewport_size: f64,
    max_scroll: f64,
) -> bool {
    if !state.has_measured_layout() {
        return false;
    }
    let Some(cur_vp) = state.viewport_size() else {
        return false;
    };
    let Some(cur_max) = state.max_scroll() else {
        return false;
    };
    if (cur_vp - viewport_size).abs() > LAYOUT_MEASURE_EPS_PX
        || (cur_max - max_scroll).abs() > LAYOUT_MEASURE_EPS_PX
    {
        return false;
    }
    let cur_boxes = state.slide_boxes();
    if cur_boxes.len() != slide_boxes.len() {
        return false;
    }
    cur_boxes.iter().zip(slide_boxes.iter()).all(|(a, b)| {
        (a.start - b.start).abs() <= LAYOUT_MEASURE_EPS_PX
            && (a.size - b.size).abs() <= LAYOUT_MEASURE_EPS_PX
    })
}

/// Computes `(slide_boxes, viewport_size, padding_start, max_scroll)` from live DOM rects.
///
/// Slide offsets are measured relative to `track_rect`, which algebraically cancels any
/// CSS `translate3d(...)` applied to the track (including mid-transition and mid-drag).
pub(crate) fn compute_measured_layout(
    viewport_rect: Option<Rect2D>,
    track_rect: Rect2D,
    slide_rects: &[Rect2D],
    orientation: CarouselOrientation,
    direction: Direction,
    current_track_translate_y: f64,
) -> Option<(Vec<CarouselSlideBox>, f64, f64, f64)> {
    if slide_rects.is_empty() {
        return None;
    }

    let track_axis_size = match orientation {
        CarouselOrientation::Horizontal => track_rect.width,
        CarouselOrientation::Vertical => track_rect.height,
    };
    if !track_axis_size.is_finite() || track_axis_size <= 0.0 {
        return None;
    }

    // Detect whether the host laid out horizontal RTL slides right-to-left (standard CSS/Web)
    // or left-to-right (layout engines without RTL flex reversal).
    let measure_rtl_from_right = match (orientation, direction) {
        (CarouselOrientation::Horizontal, Direction::Rtl) => {
            if slide_rects.len() >= 2 {
                let first = slide_rects[0];
                let last = slide_rects[slide_rects.len() - 1];
                last.x < first.x
            } else {
                let first = slide_rects[0];
                let track_right = track_rect.x + track_rect.width;
                let first_right = first.x + first.width;
                (track_right - first_right).abs() <= (first.x - track_rect.x).abs()
            }
        }
        _ => false,
    };

    let mut slide_boxes = Vec::with_capacity(slide_rects.len());
    for &rect in slide_rects {
        let (raw_start, size) = match orientation {
            CarouselOrientation::Horizontal => {
                let start = if measure_rtl_from_right {
                    (track_rect.x + track_rect.width) - (rect.x + rect.width)
                } else {
                    rect.x - track_rect.x
                };
                (start, rect.width)
            }
            CarouselOrientation::Vertical => (rect.y - track_rect.y, rect.height),
        };
        if !raw_start.is_finite() || !size.is_finite() || size <= 0.0 {
            return None;
        }
        let start = if raw_start.abs() < 0.01 {
            0.0
        } else {
            raw_start
        };
        slide_boxes.push(CarouselSlideBox::new(start, size));
    }

    let content_end = slide_boxes
        .iter()
        .map(CarouselSlideBox::end)
        .fold(0.0_f64, f64::max);
    if !content_end.is_finite() || content_end <= 0.0 {
        return None;
    }

    let viewport_size = match orientation {
        CarouselOrientation::Horizontal => track_axis_size,
        CarouselOrientation::Vertical => {
            if track_axis_size < content_end - 0.5 {
                // Track carries an explicit height smaller than total slide span
                // (e.g. `CarouselContent { class: "-mt-1 h-[270px]" }`).
                track_axis_size
            } else if let Some(vp) = viewport_rect
                && vp.height.is_finite()
                && vp.height > 0.0
                && vp.height + 0.5 < track_axis_size
            {
                // Distinguish an auto-height track clipped by a fixed-height viewport from a
                // fixed-height track with a negative top margin whose slides all fit.
                let ty = if current_track_translate_y.is_finite() {
                    current_track_translate_y
                } else {
                    0.0
                };
                let untransformed_track_top = track_rect.y - ty;
                let untransformed_overflow_bottom =
                    (untransformed_track_top + track_rect.height) - (vp.y + vp.height);
                if untransformed_overflow_bottom > 1.0 {
                    let start_bleed = (vp.y - untransformed_track_top).max(0.0);
                    vp.height + start_bleed
                } else {
                    track_axis_size
                }
            } else {
                track_axis_size
            }
        }
    };

    if !viewport_size.is_finite() || viewport_size <= 0.0 {
        return None;
    }

    let padding_start = slide_boxes
        .first()
        .map(|first| if first.start > 0.5 { first.start } else { 0.0 })
        .unwrap_or(0.0);
    let raw_max_scroll = (content_end - viewport_size).max(0.0);
    let max_scroll = if raw_max_scroll < 0.5 {
        0.0
    } else {
        raw_max_scroll
    };

    Some((slide_boxes, viewport_size, padding_start, max_scroll))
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

#[derive(Clone)]
pub struct CarouselRuntimeState {
    pub state: CarouselState,
    pub relationships: CarouselRelationships,
    pub registered_slides: Vec<u64>,
    pub next_slide_token: u64,
    pub manual_slide_count: Option<usize>,
    pub pending_start_index: Option<usize>,
    pub autoplay_pending_activation: bool,
    pub autoplay_reduced_motion: bool,
    pub autoplay_user_started: bool,
    pub jump_transition: bool,
    pub pointer_down_origin: Option<(f64, f64)>,
    pub last_pointer_pos: Option<(f64, f64)>,
    pub drag_offset_px: f64,
    pub indicator_mounts: BTreeMap<usize, Rc<MountedData>>,
    pub indicator_ids: BTreeMap<usize, String>,
    pub play_toggle_id: Option<String>,
}

impl std::fmt::Debug for CarouselRuntimeState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CarouselRuntimeState")
            .field("state", &self.state)
            .field("relationships", &self.relationships)
            .field("registered_slides", &self.registered_slides)
            .field("next_slide_token", &self.next_slide_token)
            .field("manual_slide_count", &self.manual_slide_count)
            .field("pending_start_index", &self.pending_start_index)
            .field(
                "autoplay_pending_activation",
                &self.autoplay_pending_activation,
            )
            .field("autoplay_reduced_motion", &self.autoplay_reduced_motion)
            .field("autoplay_user_started", &self.autoplay_user_started)
            .field("jump_transition", &self.jump_transition)
            .field("pointer_down_origin", &self.pointer_down_origin)
            .field("last_pointer_pos", &self.last_pointer_pos)
            .field("drag_offset_px", &self.drag_offset_px)
            .field("indicator_mounts_len", &self.indicator_mounts.len())
            .field("indicator_ids", &self.indicator_ids)
            .field("play_toggle_id", &self.play_toggle_id)
            .finish()
    }
}

impl PartialEq for CarouselRuntimeState {
    fn eq(&self, other: &Self) -> bool {
        self.state == other.state
            && self.relationships == other.relationships
            && self.registered_slides == other.registered_slides
            && self.next_slide_token == other.next_slide_token
            && self.manual_slide_count == other.manual_slide_count
            && self.pending_start_index == other.pending_start_index
            && self.autoplay_pending_activation == other.autoplay_pending_activation
            && self.autoplay_reduced_motion == other.autoplay_reduced_motion
            && self.autoplay_user_started == other.autoplay_user_started
            && self.jump_transition == other.jump_transition
            && self.pointer_down_origin == other.pointer_down_origin
            && self.last_pointer_pos == other.last_pointer_pos
            && self.drag_offset_px == other.drag_offset_px
            && self.indicator_ids == other.indicator_ids
            && self.play_toggle_id == other.play_toggle_id
    }
}

impl CarouselRuntimeState {
    pub fn new(
        scope: ScopeHandle,
        options: CarouselOptions,
        manual_slide_count: Option<usize>,
    ) -> Self {
        let initial_count = manual_slide_count.unwrap_or(0);
        let state = CarouselState::new(initial_count, options);
        let pending_start_index =
            (initial_count == 0 && options.start_index > 0).then_some(options.start_index);
        let autoplay_pending_activation =
            initial_count <= 1 && options.autoplay && !options.disabled;
        Self {
            state,
            relationships: CarouselRelationships::new(scope),
            registered_slides: Vec::new(),
            next_slide_token: 1,
            manual_slide_count,
            pending_start_index,
            autoplay_pending_activation,
            autoplay_reduced_motion: false,
            autoplay_user_started: false,
            jump_transition: false,
            pointer_down_origin: None,
            last_pointer_pos: None,
            drag_offset_px: 0.0,
            indicator_mounts: BTreeMap::new(),
            indicator_ids: BTreeMap::new(),
            play_toggle_id: None,
        }
    }

    fn effective_slide_count(&self) -> usize {
        self.manual_slide_count
            .unwrap_or(self.registered_slides.len())
    }

    fn reconcile_slide_count(&mut self) -> CarouselTransition {
        let count = self.effective_slide_count();
        let transition = self.state.set_slide_count(count);
        let snap_count = self.state.snap_count();

        if let Some(start_index) = self.pending_start_index
            && snap_count > 0
        {
            let clamped = start_index.min(snap_count - 1);
            self.state.active_index = clamped;
            if snap_count > start_index {
                self.pending_start_index = None;
            }
        }

        if self.autoplay_pending_activation
            && !self.autoplay_reduced_motion
            && snap_count > 1
            && self.state.options.autoplay
            && !self.state.options.disabled
        {
            self.state.playing = true;
            self.autoplay_pending_activation = false;
        }

        transition
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct CarouselApi {
    state: Signal<CarouselRuntimeState>,
    on_select: CopyValue<Option<EventHandler<usize>>>,
    drag_guards: CopyValue<Option<DragGuards>>,
    dom_registry: CopyValue<CarouselDomRegistry>,
}

impl CarouselApi {
    fn emit_if_changed(&self, transition: CarouselTransition) {
        if transition.changed
            && let Ok(slot) = self.on_select.try_read()
            && let Some(handler) = *slot
        {
            handler.call(transition.active_index);
        }
    }

    fn apply_navigation(&self, action: CarouselAction, jump: bool) -> CarouselTransition {
        let mut sig = self.state;
        let transition = {
            let Ok(mut guard) = sig.try_write() else {
                return CarouselTransition::unchanged(0);
            };
            guard.pending_start_index = None;
            guard.autoplay_pending_activation = false;
            guard.jump_transition = jump;
            guard.state.apply(action)
        };
        self.emit_if_changed(transition);
        transition
    }

    pub fn scroll_prev(&self) {
        let _ = self.scroll_prev_with_reason(CarouselChangeReason::PreviousPress);
    }

    pub fn scroll_prev_with_reason(&self, reason: CarouselChangeReason) -> CarouselTransition {
        self.apply_navigation(CarouselAction::ScrollPrev { reason }, false)
    }

    pub fn scroll_next(&self) {
        let _ = self.scroll_next_with_reason(CarouselChangeReason::NextPress);
    }

    pub fn scroll_next_with_reason(&self, reason: CarouselChangeReason) -> CarouselTransition {
        self.apply_navigation(CarouselAction::ScrollNext { reason }, false)
    }

    pub fn scroll_to(&self, index: usize, jump: bool) {
        let _ = self.scroll_to_with_reason(index, jump, CarouselChangeReason::Imperative);
    }

    pub fn scroll_to_with_reason(
        &self,
        index: usize,
        jump: bool,
        reason: CarouselChangeReason,
    ) -> CarouselTransition {
        self.apply_navigation(CarouselAction::ScrollTo { index, reason }, jump)
    }

    pub fn handle_key_intent(&self, intent: CarouselKeyIntent) -> CarouselTransition {
        self.apply_navigation(CarouselAction::KeyDown { intent }, false)
    }

    pub fn handle_key(&self, key: &str) -> CarouselTransition {
        let (orientation, direction) = {
            let guard = self.state.peek();
            (guard.state.orientation(), guard.state.direction())
        };
        match CarouselKeyIntent::from_key(key, orientation, direction) {
            Some(intent) => self.handle_key_intent(intent),
            None => CarouselTransition::unchanged(self.state.peek().state.active_index()),
        }
    }

    pub fn handle_nav_key(&self, key: NavKey, modifiers: KeyModifiers) -> CarouselTransition {
        let (orientation, direction) = {
            let guard = self.state.peek();
            (guard.state.orientation(), guard.state.direction())
        };
        match CarouselKeyIntent::from_nav_key(key, modifiers, orientation, direction) {
            Some(intent) => self.handle_key_intent(intent),
            None => CarouselTransition::unchanged(self.state.peek().state.active_index()),
        }
    }

    pub fn handle_indicator_key_intent(&self, intent: CarouselKeyIntent) -> CarouselTransition {
        self.apply_navigation(CarouselAction::IndicatorKeyDown { intent }, false)
    }

    pub fn handle_indicator_nav_key(
        &self,
        key: NavKey,
        modifiers: KeyModifiers,
    ) -> CarouselTransition {
        let direction = self.state.peek().state.direction();
        match CarouselKeyIntent::from_indicator_nav_key(key, modifiers, direction) {
            Some(intent) => self.handle_indicator_key_intent(intent),
            None => CarouselTransition::unchanged(self.state.peek().state.active_index()),
        }
    }

    pub fn can_scroll_prev(&self) -> bool {
        self.state.read().state.can_scroll_prev()
    }

    pub fn can_scroll_next(&self) -> bool {
        self.state.read().state.can_scroll_next()
    }

    pub fn selected_scroll_snap(&self) -> usize {
        self.state.read().state.selected_scroll_snap()
    }

    pub fn active_index(&self) -> usize {
        self.selected_scroll_snap()
    }

    pub fn scroll_snap_list(&self) -> Vec<f64> {
        self.state.read().state.scroll_snap_list()
    }

    pub fn slide_count(&self) -> usize {
        self.state.read().state.slide_count()
    }

    pub fn snap_count(&self) -> usize {
        self.state.read().state.snap_count()
    }

    pub fn orientation(&self) -> CarouselOrientation {
        self.state.read().state.orientation()
    }

    pub fn direction(&self) -> Direction {
        self.state.read().state.direction()
    }

    pub fn options(&self) -> CarouselOptions {
        *self.state.read().state.options()
    }

    pub fn progress(&self) -> f64 {
        self.state.read().state.progress()
    }

    pub fn track_translate_px(&self) -> Option<(f64, f64)> {
        self.state.read().state.track_translate_px()
    }

    pub fn track_translate_percent(&self) -> (f64, f64) {
        self.state.read().state.track_translate_percent()
    }

    pub fn track_transform_css(&self) -> String {
        self.state.read().state.track_transform_css()
    }

    pub fn drag_offset_px(&self) -> f64 {
        self.state.read().drag_offset_px
    }

    pub fn is_jump_transition(&self) -> bool {
        self.state.read().jump_transition
    }

    pub fn is_playing(&self) -> bool {
        self.state.read().state.is_playing()
    }

    pub fn is_paused(&self) -> bool {
        self.state.read().state.is_paused()
    }

    pub fn has_pause_cause(&self, cause: CarouselPauseCause) -> bool {
        self.state.read().state.has_pause_cause(cause)
    }

    pub fn is_dragging(&self) -> bool {
        self.state.read().state.is_dragging()
    }

    pub fn is_disabled(&self) -> bool {
        self.state.read().state.is_disabled()
    }

    pub fn is_slide_active(&self, slide_index: usize) -> bool {
        self.state.read().state.is_slide_active(slide_index)
    }

    pub fn is_slide_in_view(&self, slide_index: usize) -> bool {
        self.state.read().state.is_slide_in_view(slide_index)
    }

    pub fn set_playing(&self, playing: bool) -> CarouselTransition {
        self.set_playing_with_reason(playing, CarouselPlayingChangeReason::Imperative)
    }

    pub fn set_playing_with_reason(
        &self,
        playing: bool,
        reason: CarouselPlayingChangeReason,
    ) -> CarouselTransition {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.autoplay_pending_activation = false;
            if playing {
                guard.autoplay_user_started = true;
            }
            guard.state.set_playing_with_reason(playing, reason)
        } else {
            CarouselTransition::unchanged(0)
        }
    }

    pub fn toggle_playing(&self) -> CarouselTransition {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.autoplay_pending_activation = false;
            let transition = guard.state.toggle_playing();
            if guard.state.is_playing() {
                guard.autoplay_user_started = true;
            }
            transition
        } else {
            CarouselTransition::unchanged(0)
        }
    }

    pub fn handle_focus_in(&self) -> CarouselTransition {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.autoplay_pending_activation = false;
            guard.state.handle_focus_in()
        } else {
            CarouselTransition::unchanged(0)
        }
    }

    pub fn set_paused(&self, paused: bool) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.set_paused(paused);
        }
    }

    pub fn add_pause_cause(&self, cause: CarouselPauseCause) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| guard.state.has_pause_cause(cause))
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.add_pause_cause(cause);
        }
    }

    pub fn remove_pause_cause(&self, cause: CarouselPauseCause) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| !guard.state.has_pause_cause(cause))
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.remove_pause_cause(cause);
        }
    }

    pub fn set_pause_cause(&self, cause: CarouselPauseCause, active: bool) {
        if active {
            self.add_pause_cause(cause);
        } else {
            self.remove_pause_cause(cause);
        }
    }

    pub fn set_dragging(&self, dragging: bool) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.set_dragging(dragging);
        }
    }

    pub fn set_focused_slide(&self, slide: Option<usize>) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| guard.state.focused_slide() == slide)
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.set_focused_slide(slide);
        }
    }

    pub fn clear_focused_slide(&self, slide: usize) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| guard.state.focused_slide() != Some(slide))
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write()
            && guard.state.focused_slide() == Some(slide)
        {
            guard.state.set_focused_slide(None);
        }
    }

    pub fn set_layout(
        &self,
        slide_boxes: Vec<CarouselSlideBox>,
        viewport_size: f64,
        padding_start: f64,
        max_scroll: f64,
    ) -> CarouselTransition {
        let mut sig = self.state;
        let transition = {
            let Ok(mut guard) = sig.try_write() else {
                return CarouselTransition::unchanged(0);
            };
            guard
                .state
                .set_layout(slide_boxes, viewport_size, padding_start, max_scroll)
        };
        self.emit_if_changed(transition);
        transition
    }

    pub fn clear_layout(&self) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.clear_layout();
        }
    }

    /// Measures live viewport, track, and slide DOM rects and syncs them into
    /// [`CarouselState::set_layout`] when valid geometry is available and changed.
    ///
    /// Safe before mount or during SSR: returns `false` without mutating state when
    /// DOM rects are unavailable or non-positive.
    pub fn measure_layout(&self) -> bool {
        let (
            expected_count,
            orientation,
            direction,
            track_ty_px,
            track_ty_pct,
            drag_ty,
            default_vp_id,
            default_content_id,
            rels,
        ) = match self.state.try_peek() {
            Ok(guard) => {
                if guard.state.is_disabled() {
                    return false;
                }
                let count = guard.state.slide_count();
                if count == 0 {
                    return false;
                }
                let drag_ty = if guard.state.is_dragging()
                    && guard.state.orientation() == CarouselOrientation::Vertical
                {
                    guard.drag_offset_px
                } else {
                    0.0
                };
                (
                    count,
                    guard.state.orientation(),
                    guard.state.direction(),
                    guard.state.track_translate_px().map(|(_, y)| y),
                    guard.state.track_translate_percent().1,
                    drag_ty,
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
        let current_ty =
            track_ty_px.unwrap_or_else(|| (track_ty_pct / 100.0) * track_rect.height) + drag_ty;

        let mut slide_rects = Vec::with_capacity(slide_ids.len());
        for sid in &slide_ids {
            let Some(rect) = get_element_client_rect(sid) else {
                return false;
            };
            slide_rects.push(rect);
        }

        let Some((slide_boxes, viewport_size, padding_start, max_scroll)) = compute_measured_layout(
            viewport_rect,
            track_rect,
            &slide_rects,
            orientation,
            direction,
            current_ty,
        ) else {
            return false;
        };

        if self
            .state
            .try_peek()
            .is_ok_and(|guard| layout_matches(&guard.state, &slide_boxes, viewport_size, max_scroll))
        {
            return false;
        }

        let _ = self.set_layout(slide_boxes, viewport_size, padding_start, max_scroll);
        true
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
        if let Ok(guard) = self.state.try_peek() {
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

    pub fn relationships(&self) -> CarouselRelationships {
        self.state.read().relationships.clone()
    }

    pub fn root_attrs(&self) -> CarouselRootAttrs {
        let guard = self.state.read();
        guard.state.root_attrs(&guard.relationships)
    }

    pub fn viewport_attrs(&self) -> CarouselViewportAttrs {
        let guard = self.state.read();
        guard.state.viewport_attrs(&guard.relationships)
    }

    pub fn content_attrs(&self) -> CarouselContentAttrs {
        let guard = self.state.read();
        guard.state.content_attrs(&guard.relationships)
    }

    pub fn item_attrs(&self, index: usize, in_view: bool) -> CarouselItemAttrs {
        let guard = self.state.read();
        guard.state.item_attrs(&guard.relationships, index, in_view)
    }

    pub fn previous_attrs(&self) -> CarouselStepAttrs {
        let guard = self.state.read();
        guard.state.previous_attrs(&guard.relationships)
    }

    pub fn next_attrs(&self) -> CarouselStepAttrs {
        let guard = self.state.read();
        guard.state.next_attrs(&guard.relationships)
    }

    pub fn indicator_group_attrs(&self) -> CarouselIndicatorGroupAttrs {
        let guard = self.state.read();
        guard.state.indicator_group_attrs(&guard.relationships)
    }

    pub fn indicator_attrs(&self, index: usize) -> CarouselIndicatorAttrs {
        let guard = self.state.read();
        guard.state.indicator_attrs(&guard.relationships, index)
    }

    pub fn play_toggle_attrs(&self) -> CarouselPlayToggleAttrs {
        let guard = self.state.read();
        guard.state.play_toggle_attrs(&guard.relationships)
    }

    pub(crate) fn peek_snapshot_values(&self) -> (usize, usize, usize, bool, bool) {
        if let Ok(guard) = self.state.try_peek() {
            (
                guard.state.active_index(),
                guard.state.slide_count(),
                guard.state.snap_count(),
                guard.state.is_playing(),
                guard.state.is_paused(),
            )
        } else {
            (0, 0, 0, false, false)
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn set_reduced_motion(&self, reduced: bool) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.autoplay_reduced_motion = reduced;
            if reduced {
                guard.autoplay_pending_activation = false;
                if !guard.autoplay_user_started && guard.state.is_playing() {
                    let _ = guard.state.set_playing(false);
                }
            }
        }
    }

    pub(crate) fn set_play_toggle_id(&self, id: Option<String>) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| guard.play_toggle_id == id)
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.play_toggle_id = id;
        }
    }

    pub(crate) fn play_toggle_id(&self) -> String {
        if let Ok(guard) = self.state.try_peek() {
            guard
                .play_toggle_id
                .clone()
                .unwrap_or_else(|| guard.relationships.play_toggle_id().to_owned())
        } else {
            String::new()
        }
    }

    pub(crate) fn register_indicator_mount(&self, index: usize, mounted: Rc<MountedData>) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.indicator_mounts.insert(index, mounted);
        }
    }

    pub(crate) fn unregister_indicator_mount(&self, index: usize) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.indicator_mounts.remove(&index);
        }
    }

    pub(crate) fn register_indicator_id(&self, index: usize, id: String) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| guard.indicator_ids.get(&index).is_some_and(|cur| cur == &id))
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.indicator_ids.insert(index, id);
        }
    }

    pub(crate) fn unregister_indicator_id(&self, index: usize) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.indicator_ids.remove(&index);
        }
    }

    pub(crate) fn focus_indicator(&self, index: usize) {
        let (mounted, fallback_id) = match self.state.try_peek() {
            Ok(guard) => (
                guard.indicator_mounts.get(&index).cloned(),
                guard
                    .indicator_ids
                    .get(&index)
                    .cloned()
                    .unwrap_or_else(|| guard.relationships.indicator_id(index)),
            ),
            Err(_) => return,
        };
        if let Some(mounted) = mounted {
            spawn(async move {
                let _ = mounted.set_focus(true).await;
            });
        } else if !fallback_id.is_empty() {
            focus_element_sync_or_defer(&fallback_id, FocusOptions::default());
        }
    }

    pub(crate) fn sync_on_select(&self, on_select: Option<EventHandler<usize>>) {
        let mut slot = self.on_select;
        slot.set(on_select);
    }

    pub(crate) fn sync_options(&self, options: CarouselOptions) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| *guard.state.options() == options)
        {
            return;
        }
        let mut sig = self.state;
        let disabled_now = options.disabled;
        if let Ok(mut guard) = sig.try_write() {
            if disabled_now {
                guard.pointer_down_origin = None;
                guard.last_pointer_pos = None;
                guard.drag_offset_px = 0.0;
            }
            let _ = guard.state.set_options(options);
        }
        if disabled_now {
            self.stop_drag_guards();
        }
    }

    pub(crate) fn sync_manual_slide_count(&self, manual_slide_count: Option<usize>) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| guard.manual_slide_count == manual_slide_count)
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.manual_slide_count = manual_slide_count;
            let _ = guard.reconcile_slide_count();
        }
    }

    pub(crate) fn register_slide(&self) -> u64 {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            let token = guard.next_slide_token;
            guard.next_slide_token = guard.next_slide_token.saturating_add(1);
            guard.registered_slides.push(token);
            let _ = guard.reconcile_slide_count();
            token
        } else {
            0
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
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            let before = guard.registered_slides.len();
            guard.registered_slides.retain(|&t| t != token);
            if guard.registered_slides.len() != before {
                let _ = guard.reconcile_slide_count();
            }
        }
    }

    pub(crate) fn slide_index_for_token(&self, token: u64) -> Option<usize> {
        self.state
            .read()
            .registered_slides
            .iter()
            .position(|&t| t == token)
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
        let mut sig = self.state;
        let started = if let Ok(mut guard) = sig.try_write() {
            if guard.state.is_disabled() || !guard.state.options().drag {
                return;
            }
            guard.pointer_down_origin = Some((x, y));
            guard.last_pointer_pos = Some((x, y));
            guard.drag_offset_px = 0.0;
            guard.state.set_dragging(true);
            true
        } else {
            false
        };

        if started {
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
    }

    pub(crate) fn update_pointer_drag(&self, x: f64, y: f64) {
        let mut sig = self.state;
        let mut should_stop = false;
        if let Ok(mut guard) = sig.try_write() {
            let Some((start_x, start_y)) = guard.pointer_down_origin else {
                return;
            };
            if guard.state.is_disabled() {
                guard.pointer_down_origin = None;
                guard.last_pointer_pos = None;
                guard.drag_offset_px = 0.0;
                guard.state.set_dragging(false);
                should_stop = true;
            } else {
                guard.last_pointer_pos = Some((x, y));
                let delta = match guard.state.orientation() {
                    CarouselOrientation::Horizontal => x - start_x,
                    CarouselOrientation::Vertical => y - start_y,
                };
                if delta.is_finite() {
                    guard.drag_offset_px = delta;
                }
            }
        }
        if should_stop {
            self.stop_drag_guards();
        }
    }

    pub(crate) fn finish_pointer_drag_at_last(&self) -> CarouselTransition {
        let coords = self
            .state
            .try_peek()
            .ok()
            .and_then(|guard| guard.last_pointer_pos.or(guard.pointer_down_origin));
        if let Some((x, y)) = coords {
            self.end_pointer_drag(x, y)
        } else {
            self.stop_drag_guards();
            CarouselTransition::unchanged(
                self.state
                    .try_peek()
                    .map(|g| g.state.active_index())
                    .unwrap_or(0),
            )
        }
    }

    pub(crate) fn end_pointer_drag(&self, x: f64, y: f64) -> CarouselTransition {
        self.stop_drag_guards();
        let (origin, orientation, direction, active_index) = {
            let mut sig = self.state;
            let Ok(mut guard) = sig.try_write() else {
                return CarouselTransition::unchanged(0);
            };
            let origin = guard.pointer_down_origin.take();
            guard.last_pointer_pos = None;
            guard.drag_offset_px = 0.0;
            guard.state.set_dragging(false);
            (
                origin,
                guard.state.orientation(),
                guard.state.direction(),
                guard.state.active_index(),
            )
        };

        let Some((start_x, start_y)) = origin else {
            return CarouselTransition::unchanged(active_index);
        };

        let step = match orientation {
            CarouselOrientation::Horizontal => {
                let dx = x - start_x;
                match direction {
                    Direction::Ltr => {
                        if dx <= -SWIPE_THRESHOLD_PX {
                            Some(1isize)
                        } else if dx >= SWIPE_THRESHOLD_PX {
                            Some(-1isize)
                        } else {
                            None
                        }
                    }
                    Direction::Rtl => {
                        if dx >= SWIPE_THRESHOLD_PX {
                            Some(1isize)
                        } else if dx <= -SWIPE_THRESHOLD_PX {
                            Some(-1isize)
                        } else {
                            None
                        }
                    }
                }
            }
            CarouselOrientation::Vertical => {
                let dy = y - start_y;
                if dy <= -SWIPE_THRESHOLD_PX {
                    Some(1isize)
                } else if dy >= SWIPE_THRESHOLD_PX {
                    Some(-1isize)
                } else {
                    None
                }
            }
        };

        match step {
            Some(1) => self.scroll_next_with_reason(CarouselChangeReason::Swipe),
            Some(-1) => self.scroll_prev_with_reason(CarouselChangeReason::Swipe),
            _ => CarouselTransition::unchanged(active_index),
        }
    }

    pub(crate) fn cancel_pointer_drag(&self) {
        self.stop_drag_guards();
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.pointer_down_origin = None;
            guard.last_pointer_pos = None;
            guard.drag_offset_px = 0.0;
            guard.state.set_dragging(false);
        }
    }
}

pub fn use_carousel_runtime(
    scope: ScopeHandle,
    options: CarouselOptions,
    manual_slide_count: Option<usize>,
    on_select: Option<EventHandler<usize>>,
) -> CarouselApi {
    let state = use_signal(|| CarouselRuntimeState::new(scope, options, manual_slide_count));
    let on_select_slot = use_hook(|| CopyValue::new(on_select));
    let drag_guards = use_hook(|| CopyValue::new(None::<DragGuards>));
    let dom_registry = use_hook(|| CopyValue::new(CarouselDomRegistry::default()));

    let api = CarouselApi {
        state,
        on_select: on_select_slot,
        drag_guards,
        dom_registry,
    };

    api.sync_on_select(on_select);
    api.sync_options(options);
    api.sync_manual_slide_count(manual_slide_count);

    api
}

pub fn use_carousel() -> CarouselApi {
    use_context::<CarouselApi>()
}

pub fn try_use_carousel() -> Option<CarouselApi> {
    try_consume_context::<CarouselApi>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui_sdk::carousel::CarouselAlign;

    #[test]
    fn compute_measured_layout_horizontal_fractional_basis_with_gutter_and_transform() {
        // Simulates `CarouselSize`: max-w-sm (384px) viewport + `-ms-4` (400px track) + 5 `basis-1/2` (200px) slides,
        // shifted by an active CSS translate3d(-400px, 0, 0).
        let vp = Rect2D::new(100.0, 20.0, 384.0, 200.0);
        let track = Rect2D::new(84.0 - 400.0, 20.0, 400.0, 200.0);
        let slides = vec![
            Rect2D::new(84.0 - 400.0, 20.0, 200.0, 200.0),
            Rect2D::new(284.0 - 400.0, 20.0, 200.0, 200.0),
            Rect2D::new(484.0 - 400.0, 20.0, 200.0, 200.0),
            Rect2D::new(684.0 - 400.0, 20.0, 200.0, 200.0),
            Rect2D::new(884.0 - 400.0, 20.0, 200.0, 200.0),
        ];

        let (boxes, vp_size, pad_start, max_scroll) = compute_measured_layout(
            Some(vp),
            track,
            &slides,
            CarouselOrientation::Horizontal,
            Direction::Ltr,
            0.0,
        )
        .expect("layout should resolve");

        assert_eq!(vp_size, 400.0);
        assert_eq!(pad_start, 0.0);
        assert_eq!(max_scroll, 600.0);
        assert_eq!(boxes[0], CarouselSlideBox::new(0.0, 200.0));
        assert_eq!(boxes[4], CarouselSlideBox::new(800.0, 200.0));

        let mut state = CarouselState::new(5, CarouselOptions::new().with_align(CarouselAlign::Start));
        let _ = state.set_layout(boxes, vp_size, pad_start, max_scroll);
        assert_eq!(state.snap_count(), 4);
        assert!(state.is_slide_in_view(0));
        assert!(state.is_slide_in_view(1));
        assert!(!state.is_slide_in_view(2));
        state.scroll_to(3);
        assert_eq!(state.track_translate_px(), Some((-600.0, 0.0)));
        assert!(state.is_slide_in_view(3));
        assert!(state.is_slide_in_view(4));
        assert!(!state.can_scroll_next());
    }

    #[test]
    fn compute_measured_layout_rtl_web_and_ltr_fallback_order() {
        let vp = Rect2D::new(100.0, 20.0, 320.0, 120.0);
        let track = Rect2D::new(100.0, 20.0, 336.0, 120.0);

        // True RTL flex layout (slides progress right-to-left).
        let rtl_slides = vec![
            Rect2D::new(100.0, 20.0, 336.0, 120.0),
            Rect2D::new(-236.0, 20.0, 336.0, 120.0),
        ];
        let (boxes, vp_size, _, max_scroll) = compute_measured_layout(
            Some(vp),
            track,
            &rtl_slides,
            CarouselOrientation::Horizontal,
            Direction::Rtl,
            0.0,
        )
        .expect("rtl web layout should resolve");
        assert_eq!(vp_size, 336.0);
        assert_eq!(max_scroll, 336.0);
        assert_eq!(boxes[0], CarouselSlideBox::new(0.0, 336.0));
        assert_eq!(boxes[1], CarouselSlideBox::new(336.0, 336.0));

        // LTR-ordered flex engine under `dir="rtl"`.
        let ltr_order_slides = vec![
            Rect2D::new(100.0, 20.0, 336.0, 120.0),
            Rect2D::new(436.0, 20.0, 336.0, 120.0),
        ];
        let (boxes2, vp_size2, _, max_scroll2) = compute_measured_layout(
            Some(vp),
            track,
            &ltr_order_slides,
            CarouselOrientation::Horizontal,
            Direction::Rtl,
            0.0,
        )
        .expect("rtl fallback layout should resolve");
        assert_eq!(vp_size2, 336.0);
        assert_eq!(max_scroll2, 336.0);
        assert_eq!(boxes2[0], CarouselSlideBox::new(0.0, 336.0));
        assert_eq!(boxes2[1], CarouselSlideBox::new(336.0, 336.0));
    }

    #[test]
    fn compute_measured_layout_vertical_track_height_and_fixed_viewport() {
        // Case A: shadcn `CarouselContent { class: "-mt-1 h-[270px]" }` with 5 `basis-1/2` (135px) slides.
        let vp_a = Rect2D::new(0.0, 20.0, 300.0, 266.0);
        let track_a = Rect2D::new(0.0, 16.0, 300.0, 270.0);
        let slides_a: Vec<Rect2D> = (0..5)
            .map(|i| Rect2D::new(0.0, 16.0 + (i as f64) * 135.0, 300.0, 135.0))
            .collect();
        let (_, vp_size_a, _, max_scroll_a) = compute_measured_layout(
            Some(vp_a),
            track_a,
            &slides_a,
            CarouselOrientation::Vertical,
            Direction::Ltr,
            0.0,
        )
        .expect("vertical constrained-track layout should resolve");
        assert_eq!(vp_size_a, 270.0);
        assert_eq!(max_scroll_a, 405.0);

        // Case B: fixed-height viewport (200px) clipping an auto-height vertical track (500px).
        let vp_b = Rect2D::new(0.0, 20.0, 300.0, 200.0);
        let track_b = Rect2D::new(0.0, 20.0, 300.0, 500.0);
        let slides_b: Vec<Rect2D> = (0..5)
            .map(|i| Rect2D::new(0.0, 20.0 + (i as f64) * 100.0, 300.0, 100.0))
            .collect();
        let (_, vp_size_b, _, max_scroll_b) = compute_measured_layout(
            Some(vp_b),
            track_b,
            &slides_b,
            CarouselOrientation::Vertical,
            Direction::Ltr,
            0.0,
        )
        .expect("vertical fixed-viewport layout should resolve");
        assert_eq!(vp_size_b, 200.0);
        assert_eq!(max_scroll_b, 300.0);
    }

    #[test]
    fn compute_measured_layout_rejects_empty_and_zero_size_rects() {
        let track = Rect2D::new(0.0, 0.0, 400.0, 100.0);
        assert!(
            compute_measured_layout(
                Some(track),
                track,
                &[],
                CarouselOrientation::Horizontal,
                Direction::Ltr,
                0.0,
            )
            .is_none()
        );
        assert!(
            compute_measured_layout(
                Some(track),
                Rect2D::new(0.0, 0.0, 0.0, 0.0),
                &[Rect2D::new(0.0, 0.0, 200.0, 100.0)],
                CarouselOrientation::Horizontal,
                Direction::Ltr,
                0.0,
            )
            .is_none()
        );
        assert!(
            compute_measured_layout(
                Some(track),
                track,
                &[Rect2D::new(0.0, 0.0, 0.0, 100.0)],
                CarouselOrientation::Horizontal,
                Direction::Ltr,
                0.0,
            )
            .is_none()
        );
    }
}
