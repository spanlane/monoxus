use dioxus::prelude::*;
use ui_sdk::foundation::overlay::Rect2D;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use ui_sdk::slider::{
    Direction, Orientation, SliderControlAttributes, SliderDefinition, SliderIndicatorAttributes,
    SliderLabelAttributes, SliderLabelPosition, SliderMarkAttributes, SliderMarkLabelAttributes,
    SliderMarkLabelSide, SliderRangeAttributes, SliderRelationships, SliderRootAttributes,
    SliderThumbAttributes, SliderThumbLabelAttributes, SliderTrackAttributes, SliderValue,
    SliderValueAttributes, compute_indicator_span, format_slider_output, format_slider_values,
    get_contained_percent, get_next_custom_step_value, percent_to_value, pointer_fraction_for_axis,
    resolve_keyboard_step_delta, resolve_pressed_thumb_index, resolve_thumb_aria_label,
    resolve_thumb_collision, round_value_to_step, should_commit_drag_values, snap_to_steps,
    update_thumb_value, value_to_percent,
};

use crate::{
    foundation::{
        shared::use_direction_context,
        state::{
            ChangeOutcome, ControllableConfig, ControllableSignal, sync_signal,
            use_controllable_signal_config_with_host,
        },
    },
    host::{FocusRequest, HostHandle},
};

#[allow(clippy::ptr_arg)]
pub fn f64_vec_bits_eq(a: &Vec<f64>, b: &Vec<f64>) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|(lhs, rhs)| lhs.to_bits() == rhs.to_bits())
}

pub fn sanitize_slider_values(values: Vec<f64>, fallback: f64) -> Vec<f64> {
    let safe_fallback = if fallback.is_finite() { fallback } else { 0.0 };
    if values.is_empty() {
        return vec![safe_fallback];
    }
    values
        .into_iter()
        .map(|v| if v.is_finite() { v } else { safe_fallback })
        .collect()
}

/// Finds the index of the thumb closest in domain value to `target_value`.
pub fn find_closest_thumb(values: &[f64], target_value: f64) -> usize {
    if values.len() <= 1 {
        return 0;
    }
    let mut closest_idx = 0;
    let mut min_diff = (values[0] - target_value).abs();
    for (i, &v) in values.iter().enumerate().skip(1) {
        let diff = (v - target_value).abs();
        if diff < min_diff {
            min_diff = diff;
            closest_idx = i;
        }
    }
    closest_idx
}

/// Host-neutral reactive runtime engine coordinating state, interaction, and attribute publishing for Slider.
#[derive(Clone)]
pub struct SliderRuntime {
    pub def: Signal<SliderDefinition>,
    pub rels: SliderRelationships,
    pub values: Signal<Vec<f64>>,
    pub values_ctl: Option<ControllableSignal<Vec<f64>>>,
    pub is_single: Signal<bool>,
    pub active_thumb: Signal<Option<usize>>,
    pub is_dragging: Signal<bool>,
    pub drag_start_values: Signal<Option<Vec<f64>>>,
    pub focused_thumb: Signal<Option<usize>>,
    pub on_value_change: CopyValue<Option<EventHandler<SliderValue>>>,
    pub on_value_commit: CopyValue<Option<EventHandler<SliderValue>>>,
    pub on_value_committed: CopyValue<Option<EventHandler<SliderValue>>>,
    pub track_size: Signal<Option<f64>>,
    pub thumb_sizes: Signal<Vec<Option<f64>>>,
    pub track_id: Signal<String>,
    pub thumb_ids: Signal<Vec<Option<String>>>,
    pub thumb_drag_claimed: Signal<bool>,
    pub label_id: Signal<Option<String>>,
    pub host: HostHandle,
}

impl SliderRuntime {
    fn export_value(&self, vals: Vec<f64>) -> SliderValue {
        if *self.is_single.peek() {
            let min = self.def.peek().min;
            SliderValue::Single(vals.first().copied().unwrap_or(min))
        } else {
            SliderValue::Multiple(vals)
        }
    }

    fn emit_change(&self, vals: Vec<f64>) {
        if let Some(handler) = self.on_value_change.try_read().ok().and_then(|s| *s) {
            handler.call(self.export_value(vals));
        }
    }

    fn emit_commit(&self, vals: Vec<f64>) {
        let exported = self.export_value(vals);
        if let Some(handler) = self.on_value_commit.try_read().ok().and_then(|s| *s) {
            handler.call(exported.clone());
        }
        if let Some(handler) = self.on_value_committed.try_read().ok().and_then(|s| *s) {
            handler.call(exported);
        }
    }

    fn resolve_next_values(
        &self,
        def: &SliderDefinition,
        current_vals: &[f64],
        thumb_idx: usize,
        raw_val: f64,
    ) -> (Vec<f64>, usize) {
        if let Some(custom_steps) = def.steps.as_deref() {
            let snapped = snap_to_steps(raw_val, custom_steps);
            if def.thumb_collision_behavior.is_some() {
                let res = resolve_thumb_collision(
                    def.resolved_thumb_collision_behavior(),
                    current_vals,
                    Some(current_vals),
                    self.drag_start_values.peek().as_deref(),
                    thumb_idx,
                    snapped,
                    def.min,
                    def.max,
                    def.step,
                    def.min_steps_between_thumbs as f64,
                );
                return (res.values, res.thumb_index);
            }
            return update_thumb_value(
                current_vals,
                thumb_idx,
                snapped,
                def.min,
                def.max,
                def.step,
                Some(custom_steps),
                def.min_steps_between_thumbs,
                def.order_policy,
            );
        }

        let snapped = round_value_to_step(raw_val, def.step, def.min).clamp(def.min, def.max);
        let res = resolve_thumb_collision(
            def.resolved_thumb_collision_behavior(),
            current_vals,
            Some(current_vals),
            self.drag_start_values.peek().as_deref(),
            thumb_idx,
            snapped,
            def.min,
            def.max,
            def.step,
            def.min_steps_between_thumbs as f64,
        );
        (res.values, res.thumb_index)
    }

    pub fn propose_values_with_context(
        &mut self,
        new_vals: Vec<f64>,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        if let Some(ctl) = self.values_ctl {
            ctl.set_by_with_context(new_vals, ctx, f64_vec_bits_eq)
        } else {
            let changed = self
                .values
                .try_peek()
                .is_ok_and(|cur| !f64_vec_bits_eq(&cur, &new_vals));
            if changed {
                self.values.set(new_vals);
                ChangeOutcome::Committed(ctx)
            } else {
                ChangeOutcome::Unchanged
            }
        }
    }

    /// Resets slider values on enclosing `<form>` reset, respecting controlled ownership.
    pub fn reset_values(&mut self, initial_values: Vec<f64>) {
        let outcome = self.propose_values_with_context(
            initial_values.clone(),
            ChangeContext::new(ChangeReason::Reset, ChangeSource::Programmatic),
        );
        if outcome.is_accepted() && self.values_ctl.is_none() {
            self.emit_change(initial_values);
        }
    }

    /// Clamps and snaps agent-supplied values through [`SliderDefinition`], proposes them via
    /// the controllable transition gate, and emits commit callbacks when accepted.
    pub fn set_from_agent(
        &mut self,
        requested: Vec<f64>,
        ctx: ChangeContext,
    ) -> (ChangeOutcome, Vec<f64>) {
        let def = self.def.peek().clone();
        let mut vals = self.values.peek().clone();
        if vals.is_empty() {
            vals.push(def.min);
        }
        let target_len = vals.len();
        for (idx, &raw_val) in requested.iter().take(target_len).enumerate() {
            let (next_vals, _) = self.resolve_next_values(&def, &vals, idx, raw_val);
            vals = next_vals;
        }
        let outcome = self.propose_values_with_context(vals.clone(), ctx);
        if outcome.is_accepted() {
            if self.values_ctl.is_none() {
                self.emit_change(vals.clone());
            }
            self.emit_commit(vals.clone());
        }
        (outcome, vals)
    }

    /// Computes the normalized `[0.0, 1.0]` pointer fraction along the slider track given orientation,
    /// reading direction, and inversion.
    pub fn compute_pointer_fraction(&self, client_x: f64, client_y: f64, rect: &Rect2D) -> f64 {
        let def = self.def.peek();
        let (pointer_pos, track_start, track_size) = match def.orientation {
            Orientation::Vertical => (client_y, rect.top(), rect.height.max(1.0)),
            _ => (client_x, rect.left(), rect.width.max(1.0)),
        };
        pointer_fraction_for_axis(
            pointer_pos,
            track_start,
            track_size,
            0.0,
            0.0,
            0.0,
            def.orientation,
            def.direction,
            def.inverted,
        )
    }

    /// Resolves which thumb index should own a pointer press at `(client_x, client_y)`.
    pub fn resolve_pressed_thumb(
        &self,
        pressed_thumb_index: Option<usize>,
        client_x: f64,
        client_y: f64,
        rect: &Rect2D,
    ) -> usize {
        let def = self.def.peek();
        let values = self.values.peek();
        let fraction = self.compute_pointer_fraction(client_x, client_y, rect);
        let pointer_value = percent_to_value(fraction * 100.0, def.min, def.max);
        resolve_pressed_thumb_index(&values, pressed_thumb_index, pointer_value, def.max)
            .unwrap_or(0)
    }

    fn mark_geometry(&self, value: f64) -> (f64, bool, bool, f64) {
        let def = self.def.read();
        let values = self.current_values();
        let raw_pct = value_to_percent(value, def.min, def.max);

        let (range_min, range_max) = if values.len() <= 1 {
            let val = values.first().copied().unwrap_or(def.min);
            (def.min, val)
        } else {
            let min_val = values.iter().copied().fold(f64::INFINITY, f64::min);
            let max_val = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            (min_val, max_val)
        };

        let is_bounded = value >= range_min && value <= range_max;
        let is_selected = values.iter().any(|&v| (v - value).abs() < 1e-9);

        let t_size = *self.track_size.read();
        let th_size = self.thumb_sizes.read().first().copied().flatten();
        let effective_pct = get_contained_percent(
            raw_pct,
            def.thumb_alignment,
            def.track_padding,
            t_size,
            th_size,
        );

        (raw_pct, is_bounded, is_selected, effective_pct)
    }

    pub fn resolved_track_id(&self) -> String {
        self.track_id.peek().clone()
    }

    pub fn register_track_id(&mut self, id: String) {
        sync_signal(&mut self.track_id, id);
    }

    pub fn register_label_id(&self, id: String) {
        let mut label_id = self.label_id;
        if let Ok(mut slot) = label_id.try_write()
            && slot.as_deref() != Some(id.as_str())
        {
            *slot = Some(id);
        }
    }

    pub fn unregister_label_id(&self, id: &str) {
        let mut label_id = self.label_id;
        if let Ok(mut slot) = label_id.try_write()
            && slot.as_deref() == Some(id)
        {
            *slot = None;
        }
    }

    pub fn resolved_thumb_id(&self, idx: usize) -> String {
        self.thumb_ids
            .peek()
            .get(idx)
            .and_then(|o| o.clone())
            .unwrap_or_else(|| self.rels.thumb_id(idx))
    }

    pub fn register_thumb_id(&mut self, idx: usize, id: String) {
        let mut ids = self.thumb_ids.peek().clone();
        if ids.len() <= idx {
            ids.resize(idx + 1, None);
        }
        if ids[idx].as_deref() != Some(&id) {
            ids[idx] = Some(id);
            self.thumb_ids.set(ids);
        }
    }

    pub fn current_values(&self) -> Vec<f64> {
        (self.values)()
    }

    pub fn formatted_values(&self) -> Vec<String> {
        format_slider_values(&self.current_values())
    }

    pub fn formatted_output(&self) -> String {
        format_slider_output(&self.current_values())
    }

    pub fn root_attrs(&self) -> SliderRootAttributes {
        let def = self.def.read();
        SliderRootAttributes::new(
            self.rels.root_id().to_string(),
            def.orientation,
            def.direction,
            def.disabled,
        )
        .with_aria_labelledby(self.label_id.read().clone())
        .with_dragging(*self.is_dragging.read())
        .with_readonly(def.read_only)
    }

    pub fn control_attrs(&self) -> SliderControlAttributes {
        let def = self.def.read();
        SliderControlAttributes::new(
            self.rels.control_id().to_string(),
            def.orientation,
            def.disabled,
        )
        .with_dragging(*self.is_dragging.read())
        .with_readonly(def.read_only)
    }

    pub fn track_attrs(&self) -> SliderTrackAttributes {
        let def = self.def.read();
        SliderTrackAttributes::new(
            self.rels.track_id().to_string(),
            def.orientation,
            def.disabled,
        )
        .with_dragging(*self.is_dragging.read())
        .with_readonly(def.read_only)
    }

    pub fn range_attrs(&self) -> SliderRangeAttributes {
        let def = self.def.read();
        let values = self.current_values();
        let t_size = *self.track_size.read();
        let thumb_sizes = self.thumb_sizes.read();
        let (start_pct, end_pct) = compute_indicator_span(
            &values,
            def.min,
            def.max,
            def.thumb_alignment,
            def.track_padding,
            t_size,
            &thumb_sizes,
        );

        SliderRangeAttributes::new(
            self.rels.range_id().to_string(),
            def.orientation,
            def.direction,
            def.inverted,
            def.disabled,
            start_pct,
            end_pct,
        )
        .with_dragging(*self.is_dragging.read())
        .with_readonly(def.read_only)
    }

    pub fn indicator_attrs(&self) -> SliderIndicatorAttributes {
        let mut attrs = self.range_attrs();
        attrs.id = self.rels.indicator_id().to_string();
        attrs
    }

    pub fn label_attrs(&self) -> SliderLabelAttributes {
        let def = self.def.read();
        SliderLabelAttributes::new(
            self.rels.label_id().to_string(),
            def.orientation,
            def.disabled,
        )
        .with_dragging(*self.is_dragging.read())
        .with_readonly(def.read_only)
    }

    pub fn value_attrs(&self) -> SliderValueAttributes {
        let def = self.def.read();
        SliderValueAttributes::new(
            self.rels.value_id().to_string(),
            def.orientation,
            def.disabled,
        )
        .with_dragging(*self.is_dragging.read())
        .with_readonly(def.read_only)
    }

    pub fn thumb_attrs(
        &self,
        index: usize,
        user_aria_label: Option<String>,
        aria_labelledby: Option<String>,
        aria_valuetext: Option<String>,
    ) -> SliderThumbAttributes {
        let def = self.def.read();
        let values = self.current_values();
        let val = values.get(index).copied().unwrap_or(def.min);
        let raw_pct = value_to_percent(val, def.min, def.max);

        let t_size = *self.track_size.read();
        let th_size = self.thumb_sizes.read().get(index).copied().flatten();
        let effective_pct = get_contained_percent(
            raw_pct,
            def.thumb_alignment,
            def.track_padding,
            t_size,
            th_size,
        );

        let is_active = *self.active_thumb.read() == Some(index);
        let aria_label = resolve_thumb_aria_label(user_aria_label.as_deref(), index, values.len());
        let resolved_labelledby = aria_labelledby.or_else(|| self.label_id.read().clone());

        SliderThumbAttributes::new(
            self.rels.thumb_id(index),
            val,
            def.min,
            def.max,
            def.orientation,
            def.direction,
            def.inverted,
            def.disabled,
            is_active,
            effective_pct,
            aria_label,
            resolved_labelledby,
            aria_valuetext,
        )
        .with_index(index)
        .with_dragging(*self.is_dragging.read())
        .with_readonly(def.read_only)
    }

    pub fn mark_attrs(&self, value: f64) -> SliderMarkAttributes {
        let def = self.def.read();
        let (raw_pct, is_bounded, is_selected, effective_pct) = self.mark_geometry(value);

        SliderMarkAttributes::new(
            self.rels.mark_id((raw_pct * 100.0) as usize),
            value,
            def.orientation,
            def.direction,
            def.inverted,
            def.disabled,
            is_bounded,
            is_selected,
            effective_pct,
        )
    }

    pub fn mark_label_attrs(
        &self,
        value: f64,
        position: Option<SliderMarkLabelSide>,
    ) -> SliderMarkLabelAttributes {
        let def = self.def.read();
        let (raw_pct, is_bounded, is_selected, effective_pct) = self.mark_geometry(value);
        let pos = position.unwrap_or(match def.orientation {
            Orientation::Vertical => SliderMarkLabelSide::Right,
            _ => SliderMarkLabelSide::Bottom,
        });

        SliderMarkLabelAttributes::new(
            self.rels.mark_label_id((raw_pct * 100.0) as usize),
            value,
            pos,
            def.orientation,
            def.direction,
            def.inverted,
            def.disabled,
            is_bounded,
            is_selected,
            effective_pct,
        )
    }

    pub fn thumb_label_attrs(
        &self,
        index: usize,
        position: Option<SliderLabelPosition>,
    ) -> SliderThumbLabelAttributes {
        let def = self.def.read();
        let values = self.current_values();
        let val = values.get(index).copied().unwrap_or(def.min);
        let raw_pct = value_to_percent(val, def.min, def.max);

        let is_active = *self.active_thumb.read() == Some(index);
        let pos = position.unwrap_or(match def.orientation {
            Orientation::Vertical => SliderLabelPosition::Left,
            _ => SliderLabelPosition::Top,
        });

        let t_size = *self.track_size.read();
        let th_size = self.thumb_sizes.read().get(index).copied().flatten();
        let effective_pct = get_contained_percent(
            raw_pct,
            def.thumb_alignment,
            def.track_padding,
            t_size,
            th_size,
        );

        SliderThumbLabelAttributes::new(
            self.rels.thumb_label_id(index),
            val,
            pos,
            def.orientation,
            def.direction,
            def.inverted,
            def.disabled,
            is_active,
            effective_pct,
        )
    }

    /// Starts a drag interaction for the thumb at `thumb_idx` (returns `true` if started).
    pub fn start_drag(&mut self, thumb_idx: usize) -> bool {
        let def = self.def.peek();
        if def.disabled || def.read_only {
            return false;
        }
        drop(def);
        self.is_dragging.set(true);
        self.active_thumb.set(Some(thumb_idx));
        self.drag_start_values.set(Some(self.values.peek().clone()));
        self.host.focus().focus_by_id(
            &self.resolved_thumb_id(thumb_idx),
            FocusRequest::programmatic(),
        );
        true
    }

    /// Updates the active thumb's position from pointer coordinates against the measured rect.
    pub fn update_pointer_coord(&mut self, client_x: f64, client_y: f64, rect: &Rect2D) {
        let def = self.def.peek().clone();
        if def.disabled || def.read_only || !*self.is_dragging.peek() {
            return;
        }
        let Some(active_idx) = *self.active_thumb.peek() else {
            return;
        };

        let percent = self.compute_pointer_fraction(client_x, client_y, rect) * 100.0;
        let raw_val = percent_to_value(percent, def.min, def.max);

        let current_vals = self.values.peek().clone();
        let (new_vals, new_active_idx) =
            self.resolve_next_values(&def, &current_vals, active_idx, raw_val);

        let outcome = self.propose_values_with_context(
            new_vals.clone(),
            ChangeContext::new(ChangeReason::Drag, ChangeSource::Mouse),
        );
        if outcome.is_accepted() {
            self.active_thumb.set(Some(new_active_idx));
            if new_active_idx != active_idx {
                self.host.focus().focus_by_id(
                    &self.resolved_thumb_id(new_active_idx),
                    FocusRequest::programmatic(),
                );
            }
            if self.values_ctl.is_none() {
                self.emit_change(new_vals);
            }
        }
    }

    /// Ends an active drag interaction, committing changed values when valid.
    pub fn end_drag(&mut self) -> bool {
        if !*self.is_dragging.peek() {
            return false;
        }
        self.is_dragging.set(false);

        let start_vals = self.drag_start_values.take();
        let current_vals = self.values.peek().clone();

        if should_commit_drag_values(start_vals.as_deref(), &current_vals)
            && start_vals.as_ref() != Some(&current_vals)
        {
            self.emit_commit(current_vals);
        }

        self.active_thumb.set(None);
        true
    }

    /// Dispatches keyboard step adjustments with unified modifier/IME/`default_action_enabled` guards.
    /// Returns `true` when the key was handled (callers should prevent default).
    #[allow(clippy::too_many_arguments)]
    pub fn handle_keydown_guarded(
        &mut self,
        thumb_idx: usize,
        key: &str,
        shift_key: bool,
        alt_key: bool,
        ctrl_key: bool,
        meta_key: bool,
        is_composing: bool,
        default_action_enabled: bool,
    ) -> bool {
        if !default_action_enabled || alt_key || ctrl_key || meta_key || is_composing {
            return false;
        }
        self.handle_keydown(thumb_idx, key, shift_key)
    }

    /// Dispatches keyboard step adjustments for the specified thumb.
    /// Returns `true` when the key was handled.
    pub fn handle_keydown(&mut self, thumb_idx: usize, key: &str, shift_key: bool) -> bool {
        let def = self.def.peek().clone();
        if def.disabled || def.read_only {
            return false;
        }

        let values = self.values.peek().clone();
        if thumb_idx >= values.len() {
            return false;
        }

        let current_val = values[thumb_idx];
        let target_val = if key == "Home" {
            def.min
        } else if key == "End" {
            def.max
        } else if let Some((direction, delta)) = resolve_keyboard_step_delta(
            key,
            def.orientation,
            def.direction,
            def.inverted,
            def.step,
            def.large_step,
            shift_key,
        ) {
            if let Some(custom_steps) = def.steps.as_deref() {
                let mult = if shift_key || matches!(key, "PageUp" | "PageDown") {
                    10
                } else {
                    1
                };
                get_next_custom_step_value(current_val, custom_steps, direction, mult)
            } else {
                let raw = current_val + (direction as f64) * delta;
                raw.clamp(def.min, def.max)
            }
        } else {
            return false;
        };

        let (new_vals, new_active_idx) =
            self.resolve_next_values(&def, &values, thumb_idx, target_val);

        let outcome = self.propose_values_with_context(
            new_vals.clone(),
            ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Keyboard),
        );
        if outcome.is_accepted() {
            self.active_thumb.set(Some(new_active_idx));
            if new_active_idx != thumb_idx {
                self.host.focus().focus_by_id(
                    &self.resolved_thumb_id(new_active_idx),
                    FocusRequest::keyboard(),
                );
            }
            if self.values_ctl.is_none() {
                self.emit_change(new_vals.clone());
            }
            self.emit_commit(new_vals);
        }
        true
    }
}

/// Context struct holding [`SliderRuntime`] for child components.
#[derive(Clone)]
pub struct SliderContext(pub SliderRuntime);

pub fn use_slider_context() -> SliderContext {
    use_context::<SliderContext>()
}

pub fn try_use_slider_context() -> Option<SliderContext> {
    try_consume_context::<SliderContext>()
}

/// Internal reactive form/ARIA state propagated from `SliderRoot` to `SliderThumb`.
#[derive(Clone, Copy, PartialEq)]
pub struct SliderFieldState {
    pub required: Signal<bool>,
    pub invalid: Signal<bool>,
    pub invalid_override: Signal<Option<bool>>,
    pub aria_describedby: Signal<Option<String>>,
}

pub fn try_use_slider_field_state() -> Option<SliderFieldState> {
    try_consume_context::<SliderFieldState>()
}

/// Initializes and binds the host-neutral reactive slider runtime hook.
#[allow(clippy::too_many_arguments)]
pub fn use_slider_runtime_with_host(
    mut def: SliderDefinition,
    rels: SliderRelationships,
    value: Option<SliderValue>,
    default_value: Option<SliderValue>,
    dir: Option<Direction>,
    on_value_change: Option<EventHandler<SliderValue>>,
    on_value_change_details: Option<EventHandler<ChangeEvent<SliderValue>>>,
    on_value_commit: Option<EventHandler<SliderValue>>,
    on_value_committed: Option<EventHandler<SliderValue>>,
    host: HostHandle,
) -> SliderRuntime {
    let resolved_direction = use_direction_context(dir);
    def = def.with_direction(resolved_direction).normalize();
    if def.track_padding.is_some_and(|p| !p.is_finite()) {
        def.track_padding = None;
    }

    let is_single = if let Some(ref v) = value {
        v.is_single()
    } else if let Some(ref dv) = default_value {
        dv.is_single()
    } else {
        true
    };

    let min_fallback = def.min;
    let mut def_sig = use_signal(|| def.clone());
    sync_signal(&mut def_sig, def);
    let mut is_single_sig = use_signal(|| is_single);
    sync_signal(&mut is_single_sig, is_single);

    let has_explicit_default = default_value.is_some();
    let default_values = default_value
        .as_ref()
        .map(SliderValue::to_vec)
        .unwrap_or_else(|| vec![min_fallback]);

    let on_value_change_vec = on_value_change.map(|cb| {
        EventHandler::new(move |vals: Vec<f64>| {
            let projected = if *is_single_sig.peek() {
                SliderValue::Single(vals.first().copied().unwrap_or(min_fallback))
            } else {
                SliderValue::Multiple(vals)
            };
            cb.call(projected);
        })
    });
    let on_value_change_details_vec = on_value_change_details.map(|cb| {
        EventHandler::new(move |ev: ChangeEvent<Vec<f64>>| {
            let projected = if *is_single_sig.peek() {
                SliderValue::Single(ev.value().first().copied().unwrap_or(min_fallback))
            } else {
                SliderValue::Multiple(ev.value().clone())
            };
            let child_ev = ChangeEvent::new(projected, ev.to_context());
            cb.call(child_ev.clone());
            if child_ev.is_canceled() {
                ev.cancel();
            }
            if child_ev.is_propagation_allowed() {
                ev.allow_propagation();
            }
        })
    });

    let values_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(value.as_ref().map(SliderValue::to_vec), default_values)
            .with_explicit_default(has_explicit_default)
            .with_on_change(on_value_change_vec)
            .with_on_change_details(on_value_change_details_vec)
            .with_sanitize(move |vals| sanitize_slider_values(vals, min_fallback))
            .with_eq(f64_vec_bits_eq)
            .with_component("SliderRoot")
            .with_prop("value"),
        host,
    );
    let initial_len = values_ctl.peek().len().max(1);

    let mut on_change_slot = use_hook(|| CopyValue::new(on_value_change));
    on_change_slot.set(on_value_change);
    let mut on_commit_slot = use_hook(|| CopyValue::new(on_value_commit));
    on_commit_slot.set(on_value_commit);
    let mut on_committed_slot = use_hook(|| CopyValue::new(on_value_committed));
    on_committed_slot.set(on_value_committed);

    let active_thumb = use_signal(|| None);
    let is_dragging = use_signal(|| false);
    let drag_start_values = use_signal(|| None);
    let focused_thumb = use_signal(|| None);
    let track_size = use_signal(|| None);
    let thumb_sizes = use_signal(|| vec![None; initial_len]);
    let track_id = use_signal(|| rels.track_id().to_string());
    let thumb_ids = use_signal(|| vec![None; initial_len]);
    let thumb_drag_claimed = use_signal(|| false);
    let label_id = use_signal(|| None);

    SliderRuntime {
        def: def_sig,
        rels,
        values: values_ctl.signal(),
        values_ctl: Some(values_ctl),
        is_single: is_single_sig,
        active_thumb,
        is_dragging,
        drag_start_values,
        focused_thumb,
        on_value_change: on_change_slot,
        on_value_commit: on_commit_slot,
        on_value_committed: on_committed_slot,
        track_size,
        thumb_sizes,
        track_id,
        thumb_ids,
        thumb_drag_claimed,
        label_id,
        host,
    }
}
