use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::carousel::state::{compute_measured_layout, layout_matches, resolve_swipe_step};
use ui_sdk::carousel::{
    CarouselAction, CarouselChangeReason, CarouselContentAttrs, CarouselIndicatorAttrs,
    CarouselIndicatorGroupAttrs, CarouselItemAttrs, CarouselKeyIntent, CarouselOptions,
    CarouselOrientation, CarouselPauseCause, CarouselPlayToggleAttrs, CarouselPlayingChangeReason,
    CarouselRelationships, CarouselRootAttrs, CarouselSlideBox, CarouselState, CarouselStepAttrs,
    CarouselTransition, CarouselViewportAttrs,
};
use ui_sdk::foundation::overlay::Rect2D;
use ui_sdk::foundation::shared::{Direction, ScopeHandle};
use ui_sdk::kernel::{KeyModifiers, NavKey};

use crate::host::{FocusRequest, HostGuard, HostHandle, NOOP_HOST};

/// Host-neutral reactive state for a `Carousel` runtime.
///
/// Substrate-specific slots (`MountedData`, DOM registries, drag observers,
/// GPU geometry caches, pointer capture sessions) live outside `monoxus-core`
/// in thin host wrappers around [`CarouselCoreApi`].
#[derive(Clone, Debug, PartialEq)]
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
    pub drag_offset_px: f64,
    pub indicator_ids: BTreeMap<usize, String>,
    pub play_toggle_id: Option<String>,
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
            drag_offset_px: 0.0,
            indicator_ids: BTreeMap::new(),
            play_toggle_id: None,
        }
    }

    pub fn with_reduced_motion(mut self, reduced: bool) -> Self {
        self.autoplay_reduced_motion = reduced;
        if reduced {
            self.autoplay_pending_activation = false;
            if !self.autoplay_user_started && self.state.is_playing() {
                let _ = self.state.set_playing(false);
            }
        }
        self
    }

    pub fn effective_slide_count(&self) -> usize {
        self.manual_slide_count
            .unwrap_or(self.registered_slides.len())
    }

    pub fn reconcile_slide_count(&mut self) -> CarouselTransition {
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

/// Host-neutral reactive API for `Carousel`.
///
/// Host crates wrap this via `Deref<Target = CarouselCoreApi>` in their public
/// `CarouselApi` type while keeping substrate-only slots (DOM `DragGuards` /
/// `CarouselDomRegistry`, GPU `MeasuredLayoutCache` / `PendingPointerDrag`)
/// outside `monoxus-core`.
#[derive(Clone, Copy, PartialEq)]
pub struct CarouselCoreApi {
    pub state: Signal<CarouselRuntimeState>,
    on_select: CopyValue<Option<EventHandler<usize>>>,
    host: HostHandle,
}

impl CarouselCoreApi {
    pub const fn host(&self) -> HostHandle {
        self.host
    }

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

    pub fn has_measured_layout(&self) -> bool {
        self.state.read().state.has_measured_layout()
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
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| guard.state.is_dragging() == dragging)
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.set_dragging(dragging);
        }
    }

    pub fn set_drag_offset_px(&self, offset_px: f64) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write()
            && guard.drag_offset_px.to_bits() != offset_px.to_bits()
        {
            guard.drag_offset_px = offset_px;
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
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| !guard.state.has_measured_layout())
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.clear_layout();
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

    pub fn peek_snapshot_values(&self) -> (usize, usize, usize, bool, bool) {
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

    pub fn peek_is_disabled(&self) -> bool {
        self.state
            .try_peek()
            .is_ok_and(|guard| guard.state.is_disabled())
    }

    pub fn peek_options(&self) -> CarouselOptions {
        self.state
            .try_peek()
            .map(|guard| *guard.state.options())
            .unwrap_or_default()
    }

    pub fn sync_reduced_motion(&self, reduced: bool) {
        let needs_update = self.state.try_peek().is_ok_and(|guard| {
            guard.autoplay_reduced_motion != reduced
                || (reduced && !guard.autoplay_user_started && guard.state.is_playing())
        });
        if !needs_update {
            return;
        }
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

    pub fn set_play_toggle_id(&self, id: Option<String>) {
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

    pub fn play_toggle_id(&self) -> String {
        if let Ok(guard) = self.state.try_peek() {
            guard
                .play_toggle_id
                .clone()
                .unwrap_or_else(|| guard.relationships.play_toggle_id().to_owned())
        } else {
            String::new()
        }
    }

    pub fn register_indicator_id(&self, index: usize, id: String) {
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

    pub fn unregister_indicator_id(&self, index: usize) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.indicator_ids.remove(&index);
        }
    }

    pub fn indicator_id(&self, index: usize) -> Option<String> {
        let guard = self.state.try_peek().ok()?;
        let id = guard
            .indicator_ids
            .get(&index)
            .cloned()
            .unwrap_or_else(|| guard.relationships.indicator_id(index));
        (!id.is_empty()).then_some(id)
    }

    pub fn focus_indicator(&self, index: usize) {
        if let Some(id) = self.indicator_id(index) {
            self.host.focus().focus_by_id(&id, FocusRequest::keyboard());
        }
    }

    pub fn sync_on_select(&self, on_select: Option<EventHandler<usize>>) {
        let mut slot = self.on_select;
        slot.set(on_select);
    }

    pub fn sync_options(&self, options: CarouselOptions) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| *guard.state.options() == options)
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            if options.disabled {
                guard.drag_offset_px = 0.0;
            }
            let _ = guard.state.set_options(options);
        }
    }

    pub fn sync_manual_slide_count(&self, manual_slide_count: Option<usize>) {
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

    pub fn register_slide(&self) -> u64 {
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

    pub fn unregister_slide(&self, token: u64) -> bool {
        if token == 0 {
            return false;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            let before = guard.registered_slides.len();
            guard.registered_slides.retain(|&t| t != token);
            if guard.registered_slides.len() != before {
                let _ = guard.reconcile_slide_count();
                return true;
            }
        }
        false
    }

    pub fn slide_index_for_token(&self, token: u64) -> Option<usize> {
        self.state
            .read()
            .registered_slides
            .iter()
            .position(|&t| t == token)
    }

    /// Computes and commits a measured carousel layout from host-supplied viewport, track, and
    /// slide bounding rects, applying vertical drag compensation and deduplicating unchanged
    /// layouts via [`layout_matches`].
    ///
    /// Returns `true` when a new layout was committed.
    pub fn commit_measured_layout(
        &self,
        viewport_rect: Option<Rect2D>,
        track_rect: Rect2D,
        slide_rects: &[Rect2D],
    ) -> bool {
        let (orientation, direction, track_ty_px, track_ty_pct, drag_ty) =
            match self.state.try_peek() {
                Ok(guard) => {
                    if guard.state.is_disabled() || guard.state.slide_count() == 0 {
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
                        guard.state.orientation(),
                        guard.state.direction(),
                        guard.state.track_translate_px().map(|(_, y)| y),
                        guard.state.track_translate_percent().1,
                        drag_ty,
                    )
                }
                Err(_) => return false,
            };

        let current_ty =
            track_ty_px.unwrap_or_else(|| (track_ty_pct / 100.0) * track_rect.height) + drag_ty;

        let Some((slide_boxes, viewport_size, padding_start, max_scroll)) = compute_measured_layout(
            viewport_rect,
            track_rect,
            slide_rects,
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

    /// Resolves a completed pointer swipe delta `(delta_x, delta_y)` against current orientation
    /// and direction and dispatches `scroll_next_with_reason` / `scroll_prev_with_reason` with
    /// [`CarouselChangeReason::Swipe`].
    pub fn dispatch_swipe_end(&self, delta_x: f64, delta_y: f64) -> CarouselTransition {
        let (orientation, direction, active_index, disabled) = match self.state.try_peek() {
            Ok(guard) => (
                guard.state.orientation(),
                guard.state.direction(),
                guard.state.active_index(),
                guard.state.is_disabled(),
            ),
            Err(_) => return CarouselTransition::unchanged(0),
        };

        if disabled {
            return CarouselTransition::unchanged(active_index);
        }

        match resolve_swipe_step(delta_x, delta_y, orientation, direction) {
            Some(1) => self.scroll_next_with_reason(CarouselChangeReason::Swipe),
            Some(-1) => self.scroll_prev_with_reason(CarouselChangeReason::Swipe),
            _ => CarouselTransition::unchanged(active_index),
        }
    }
}

pub fn use_carousel_runtime_with_host(
    scope: ScopeHandle,
    options: CarouselOptions,
    manual_slide_count: Option<usize>,
    on_select: Option<EventHandler<usize>>,
    reduced_motion: bool,
    host: HostHandle,
) -> CarouselCoreApi {
    let state = use_signal(|| {
        CarouselRuntimeState::new(scope, options, manual_slide_count)
            .with_reduced_motion(reduced_motion)
    });
    let on_select_slot = use_hook(|| CopyValue::new(on_select));

    let api = CarouselCoreApi {
        state,
        on_select: on_select_slot,
        host,
    };

    api.sync_on_select(on_select);
    api.sync_options(options);
    api.sync_manual_slide_count(manual_slide_count);
    api.sync_reduced_motion(reduced_motion);

    api
}

pub fn use_carousel_runtime(
    scope: ScopeHandle,
    options: CarouselOptions,
    manual_slide_count: Option<usize>,
    on_select: Option<EventHandler<usize>>,
) -> CarouselCoreApi {
    use_carousel_runtime_with_host(
        scope,
        options,
        manual_slide_count,
        on_select,
        false,
        NOOP_HOST,
    )
}

/// Generation-guarded, pause-aware autoplay timer hook backed by [`HostHandle::clock`].
///
/// Safety invariants:
/// - Arms `host.clock().set_timeout(...)` strictly inside `use_effect` (never during
///   render / `use_hook`), keeping SSR and native VirtualDom renders safe.
/// - Cancels the active [`HostGuard`] on effect re-run and on `use_drop`.
/// - Handles `host.clock().now_ms() == None` gracefully without zeroing remaining time.
/// - Deduplicates identical reactive snapshots via `last_timer_key`.
pub fn use_carousel_autoplay_with_host(api: CarouselCoreApi, host: HostHandle) {
    let mut autoplay_gen = use_hook(|| CopyValue::new(0u64));
    let mut remaining_ms = use_hook(|| CopyValue::new(None::<f64>));
    let mut started_at_ms = use_hook(|| CopyValue::new(None::<u64>));
    let mut last_active_index = use_hook(|| CopyValue::new(api.peek_snapshot_values().0));
    let mut last_interval_ms = use_hook(|| CopyValue::new(api.peek_options().interval_ms));
    let mut last_timer_key =
        use_hook(|| CopyValue::new(None::<(bool, bool, bool, usize, usize, u32)>));
    let timer_guard: Rc<RefCell<Option<HostGuard>>> = use_hook(|| Rc::new(RefCell::new(None)));

    use_effect({
        let timer_guard = Rc::clone(&timer_guard);
        move || {
            let playing = api.is_playing();
            let paused = api.is_paused();
            let disabled = api.is_disabled();
            let active_index = api.active_index();
            let snap_count = api.snap_count();
            let interval_ms = api.options().interval_ms;

            let key = (playing, paused, disabled, active_index, snap_count, interval_ms);
            if *last_timer_key.peek() == Some(key) {
                return;
            }
            last_timer_key.set(Some(key));

            *timer_guard.borrow_mut() = None;

            let next_gen = autoplay_gen.peek().wrapping_add(1);
            autoplay_gen.set(next_gen);

            if disabled || !playing || snap_count <= 1 {
                remaining_ms.set(None);
                started_at_ms.set(None);
                last_active_index.set(active_index);
                last_interval_ms.set(interval_ms);
                return;
            }

            if active_index != *last_active_index.peek()
                || interval_ms != *last_interval_ms.peek()
            {
                remaining_ms.set(None);
                started_at_ms.set(None);
                last_active_index.set(active_index);
                last_interval_ms.set(interval_ms);
            }

            let now_opt = host.clock().now_ms();
            let started_opt = *started_at_ms.peek();
            if let Some(started) = started_opt {
                started_at_ms.set(None);
                if let Some(now) = now_opt {
                    let elapsed = now.saturating_sub(started) as f64;
                    let base = (*remaining_ms.peek()).unwrap_or(interval_ms as f64);
                    remaining_ms.set(Some((base - elapsed).max(0.0)));
                }
            }

            if paused {
                return;
            }

            let wait_ms = (*remaining_ms.peek()).unwrap_or(interval_ms as f64).max(0.0);
            remaining_ms.set(Some(wait_ms));
            started_at_ms.set(now_opt);

            let delay_ms = wait_ms.ceil() as u64;
            let guard = host.clock().set_timeout(
                delay_ms,
                Rc::new(move || {
                    if !autoplay_gen.try_read().is_ok_and(|g| *g == next_gen) {
                        return;
                    }
                    let (_, _, snaps, playing_now, paused_now) = api.peek_snapshot_values();
                    if !playing_now || paused_now || api.peek_is_disabled() || snaps <= 1 {
                        return;
                    }
                    let mut rem = remaining_ms;
                    let mut started = started_at_ms;
                    let mut timer_key = last_timer_key;
                    let _ = rem.try_write().map(|mut w| *w = None);
                    let _ = started.try_write().map(|mut w| *w = None);
                    let _ = timer_key.try_write().map(|mut w| *w = None);
                    let _ = api.scroll_next_with_reason(CarouselChangeReason::Timeout);
                }),
            );
            *timer_guard.borrow_mut() = guard;
        }
    });

    use_drop({
        let timer_guard = Rc::clone(&timer_guard);
        move || {
            let mut gen_slot = autoplay_gen;
            if let Ok(mut g) = gen_slot.try_write() {
                *g = g.wrapping_add(1);
            }
            *timer_guard.borrow_mut() = None;
        }
    });
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui_sdk::carousel::{CarouselOptions, CarouselPauseCause};
    use ui_sdk::foundation::shared::ScopeHandle;

    use crate::host::{
        AnnounceHost, ClockHost, FocusHost, FocusRequest, HostGuard, HostHandle, NOOP_HOST,
        next_host_lane_id,
    };

    use super::{CarouselCoreApi, use_carousel_autoplay_with_host, use_carousel_runtime_with_host};

    struct PendingTimer {
        delay_ms: u64,
        armed: Rc<Cell<bool>>,
        on_fire: Rc<dyn Fn()>,
    }

    struct MockGuard(Rc<Cell<bool>>);
    impl Drop for MockGuard {
        fn drop(&mut self) {
            self.0.set(false);
        }
    }

    thread_local! {
        static MOCK_NOW: Cell<Option<u64>> = const { Cell::new(Some(1000)) };
        static MOCK_TIMERS: RefCell<Vec<PendingTimer>> = const { RefCell::new(Vec::new()) };
        static FOCUSED_IDS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    struct MockCarouselHost;

    impl FocusHost for MockCarouselHost {
        fn focus_by_id(&self, id: &str, _request: FocusRequest) {
            FOCUSED_IDS.with(|f| f.borrow_mut().push(id.to_owned()));
        }

        fn query_descendant_order(
            &self,
            _root_id: &str,
            _candidate_ids: &[&str],
        ) -> Option<Vec<String>> {
            None
        }

        fn is_focus_within(&self, _id: &str) -> bool {
            false
        }
    }

    impl ClockHost for MockCarouselHost {
        fn now_ms(&self) -> Option<u64> {
            MOCK_NOW.with(Cell::get)
        }

        fn local_today_ymd(&self) -> (i32, u8, u8) {
            (2026, 12, 21)
        }

        fn set_timeout(&self, delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
            let armed = Rc::new(Cell::new(true));
            MOCK_TIMERS.with(|q| {
                q.borrow_mut().push(PendingTimer {
                    delay_ms,
                    armed: Rc::clone(&armed),
                    on_fire,
                });
            });
            Some(HostGuard::new(MockGuard(armed)))
        }
    }

    impl AnnounceHost for MockCarouselHost {
        fn announce_polite(&self, _text: &str) {}
    }

    static MOCK_HOST_IMPL: MockCarouselHost = MockCarouselHost;

    fn mock_host() -> HostHandle {
        HostHandle::new(
            next_host_lane_id(),
            &MOCK_HOST_IMPL,
            &MOCK_HOST_IMPL,
            &MOCK_HOST_IMPL,
        )
    }

    fn drain_armed_timers() -> Vec<u64> {
        let entries: Vec<PendingTimer> =
            MOCK_TIMERS.with(|q| std::mem::take(&mut *q.borrow_mut()));
        let mut fired_delays = Vec::new();
        for entry in entries {
            if entry.armed.get() {
                fired_delays.push(entry.delay_ms);
                (entry.on_fire)();
            }
        }
        fired_delays
    }

    #[test]
    fn autoplay_preserves_remaining_time_across_pause_and_resume() {
        MOCK_NOW.with(|c| c.set(Some(1000)));
        MOCK_TIMERS.with(|q| q.borrow_mut().clear());
        let api_slot: Rc<RefCell<Option<CarouselCoreApi>>> = Rc::new(RefCell::new(None));
        let host = mock_host();

        #[component]
        fn Harness(
            api_slot: Rc<RefCell<Option<CarouselCoreApi>>>,
            host: HostHandle,
        ) -> Element {
            let opts = CarouselOptions::new()
                .with_autoplay(true)
                .with_interval_ms(4000)
                .with_loop(true);
            let api = use_carousel_runtime_with_host(
                ScopeHandle::root("carousel-1"),
                opts,
                Some(3),
                None,
                false,
                host,
            );
            use_carousel_autoplay_with_host(api, host);
            *api_slot.borrow_mut() = Some(api);
            rsx! { div {} }
        }

        let mut dom = VirtualDom::new_with_props(
            Harness,
            HarnessProps {
                api_slot: Rc::clone(&api_slot),
                host,
            },
        );
        dom.rebuild_in_place();

        // SSR/render safety: zero timers armed during initial render body before use_effect
        MOCK_TIMERS.with(|q| {
            assert!(
                q.borrow().is_empty(),
                "autoplay must not arm timers before use_effect"
            );
        });

        // Flush use_effect -> arms full 4000ms interval
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        MOCK_TIMERS.with(|q| {
            let timers = q.borrow();
            assert_eq!(timers.len(), 1);
            assert_eq!(timers[0].delay_ms, 4000);
            assert!(timers[0].armed.get());
        });

        // Advance clock by 1500ms, then pause -> previous timer cancelled
        MOCK_NOW.with(|c| c.set(Some(2500)));
        let api = api_slot.borrow().expect("api initialized");
        api.add_pause_cause(CarouselPauseCause::Hover);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        MOCK_TIMERS.with(|q| {
            let timers = q.borrow();
            assert_eq!(timers.len(), 1);
            assert!(!timers[0].armed.get(), "paused timer must be cancelled");
        });

        // Advance clock while paused (should not consume remaining time), then resume
        MOCK_NOW.with(|c| c.set(Some(9000)));
        api.remove_pause_cause(CarouselPauseCause::Hover);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        let fired = drain_armed_timers();
        assert_eq!(fired, vec![2500], "resume must arm only remaining 2500ms");
        assert_eq!(api.peek_snapshot_values().0, 1, "timeout must advance slide");
    }

    #[test]
    fn autoplay_handles_none_clock_and_noop_host_safely() {
        MOCK_NOW.with(|c| c.set(None));
        MOCK_TIMERS.with(|q| q.borrow_mut().clear());
        let api_slot: Rc<RefCell<Option<CarouselCoreApi>>> = Rc::new(RefCell::new(None));
        let host = mock_host();

        #[component]
        fn Harness(
            api_slot: Rc<RefCell<Option<CarouselCoreApi>>>,
            host: HostHandle,
        ) -> Element {
            let opts = CarouselOptions::new()
                .with_autoplay(true)
                .with_interval_ms(3000)
                .with_loop(true);
            let api = use_carousel_runtime_with_host(
                ScopeHandle::root("carousel-2"),
                opts,
                Some(3),
                None,
                false,
                host,
            );
            use_carousel_autoplay_with_host(api, host);
            *api_slot.borrow_mut() = Some(api);
            rsx! { div {} }
        }

        let mut dom = VirtualDom::new_with_props(
            Harness,
            HarnessProps {
                api_slot: Rc::clone(&api_slot),
                host,
            },
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        // Pause and resume with None clock -> retains full 3000ms without underflow
        let api = api_slot.borrow().expect("api initialized");
        api.add_pause_cause(CarouselPauseCause::Hover);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        api.remove_pause_cause(CarouselPauseCause::Hover);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        let fired = drain_armed_timers();
        assert_eq!(fired, vec![3000]);
        assert_eq!(api.peek_snapshot_values().0, 1);

        // NOOP_HOST never panics during SSR/headless mount
        #[component]
        fn NoopHarness() -> Element {
            let opts = CarouselOptions::new().with_autoplay(true);
            let api = use_carousel_runtime_with_host(
                ScopeHandle::root("carousel-3"),
                opts,
                Some(2),
                None,
                false,
                NOOP_HOST,
            );
            use_carousel_autoplay_with_host(api, NOOP_HOST);
            assert!(!api.has_measured_layout());
            rsx! { div {} }
        }

        let mut noop_dom = VirtualDom::new(NoopHarness);
        noop_dom.rebuild_in_place();
    }

    #[test]
    fn focus_indicator_delegates_to_host_focus() {
        FOCUSED_IDS.with(|f| f.borrow_mut().clear());
        let host = mock_host();

        #[component]
        fn Harness(host: HostHandle) -> Element {
            let api = use_carousel_runtime_with_host(
                ScopeHandle::root("carousel-4"),
                CarouselOptions::new(),
                Some(3),
                None,
                false,
                host,
            );
            api.register_indicator_id(1, "ind-1".to_owned());
            api.focus_indicator(1);
            rsx! { div {} }
        }

        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { host });
        dom.rebuild_in_place();

        FOCUSED_IDS.with(|f| {
            assert_eq!(f.borrow().as_slice(), &["ind-1"]);
        });
    }
}
