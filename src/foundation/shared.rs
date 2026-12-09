use std::{borrow::Cow, cell::Cell, rc::Rc};

use dioxus::prelude::*;

pub use ui_sdk::foundation::shared::*;

use super::{
    browser::{
        PresenceMonitorEvent, ResizeObserverBox, is_element_animating,
        measure_disclosure_natural_size, spawn_root_task, start_presence_monitor,
        start_resize_monitor,
    },
    config::MonoxusConfigContext,
    overlay::{PresenceCloseCycleId, PresenceHandle, WatcherSlot, use_watcher_slot},
    state::sync_signal,
};

pub const MOUNT_ANIMATION_GUARD_STYLE: &str =
    "animation-name: none; animation-duration: 0s; transition-duration: 0s;";

#[derive(Clone, Copy)]
pub struct DirectionContext(pub Signal<Direction>);

#[component]
pub fn DirectionProvider(dir: Direction, children: Element) -> Element {
    let parent_config = use_hook(|| try_consume_context::<MonoxusConfigContext>());
    let inherited_portal = parent_config.and_then(|ctx| (ctx.default_portal_to)());
    let inherited_locale = parent_config.and_then(|ctx| (ctx.default_locale)());

    let mut signal = use_signal(|| dir);
    sync_signal(&mut signal, dir);

    let mut cfg_dir = use_signal(|| Some(dir));
    sync_signal(&mut cfg_dir, Some(dir));

    let mut cfg_portal = use_signal(|| inherited_portal.clone());
    sync_signal(&mut cfg_portal, inherited_portal);

    let mut cfg_locale = use_signal(|| inherited_locale.clone());
    sync_signal(&mut cfg_locale, inherited_locale);

    use_context_provider(|| DirectionContext(signal));
    use_context_provider(|| MonoxusConfigContext {
        dir: cfg_dir,
        default_portal_to: cfg_portal,
        default_locale: cfg_locale,
    });
    children
}

/// Returns the active [`Direction`] from `MonoxusConfigContext` or `DirectionContext` only when
/// an explicit direction provider is mounted in the component tree.
///
/// Returns `None` when no provider sets a direction so portals and overlay surfaces preserve
/// DOM-level `dir` inheritance instead of forcing `dir="ltr"`.
pub fn use_active_direction_context() -> Option<Direction> {
    let config_ctx = try_consume_context::<MonoxusConfigContext>();
    let inherited = try_consume_context::<DirectionContext>();
    if let Some(dir) = config_ctx.and_then(|ctx| (ctx.dir)()) {
        return Some(dir);
    }
    if let Some(ctx) = inherited {
        return Some((ctx.0)());
    }
    None
}

pub fn use_direction_context(override_direction: Option<Direction>) -> Direction {
    if let Some(dir) = override_direction {
        return dir;
    }
    use_active_direction_context().unwrap_or(Direction::Ltr)
}

fn extract_inline_style_prop<'a>(inline_style: &'a str, property: &str) -> Option<&'a str> {
    let mut found = None;
    for decl in inline_style.split(';') {
        if let Some((name, val)) = decl.split_once(':')
            && name.trim().eq_ignore_ascii_case(property)
        {
            let v = val.trim();
            if !v.is_empty() {
                found = Some(v);
            }
        }
    }
    found
}

/// Imperatively clears the three mount-guard inline CSS properties on `element_id` via `oxidase`
/// so `dioxus-interpreter-js`'s property-preserving `case "style"` update cannot leave them stuck
/// after the guard lifts (`radix-ui` `collapsible.tsx:168-196` imperative clear pattern).
/// User-authored inline declarations with different values are preserved.
fn clear_mount_animation_guard_inline_styles(element_id: &str) {
    if element_id.is_empty() {
        return;
    }
    if let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(element_id)
    {
        let raw_style = el.get_attribute("style");
        for (prop, guard_val) in [
            ("animation-name", "none"),
            ("animation-duration", "0s"),
            ("transition-duration", "0s"),
        ] {
            let should_remove = match raw_style
                .as_deref()
                .and_then(|s| extract_inline_style_prop(s, prop))
            {
                Some(current) => current.eq_ignore_ascii_case(guard_val),
                None => true,
            };
            if should_remove {
                let _ = el.remove_style_property(prop);
            }
        }
    }
}

/// Declarative mount-open animation block cleared after 1 frame or immediate state change
/// (`bits#2209`), with teardown invalidation so unmounting mid-frame never panics (`bits#2149`)
/// and post-commit inline property removal so `dioxus-interpreter-js` does not restore cleared
/// guard declarations when sibling CSS variables keep the `style` attribute present.
pub fn use_mount_animation_guard_for_id(
    element_id: &str,
    current_active: bool,
) -> Option<&'static str> {
    let initial_active = use_hook(|| current_active);
    let mut guard_active = use_signal(|| initial_active);
    let mut was_guarded = use_hook(|| CopyValue::new(initial_active));
    let mut id_slot = use_hook(|| CopyValue::new(element_id.to_owned()));
    let alive = use_hook(|| CopyValue::new(true));
    let mut guard_gen = use_hook(|| CopyValue::new(0_u64));

    if id_slot
        .try_read()
        .is_ok_and(|cur| cur.as_str() != element_id)
    {
        id_slot.set(element_id.to_owned());
    }

    if *guard_active.peek() && current_active != initial_active {
        guard_active.set(false);
        let next_gen = guard_gen.try_read().map(|g| g.wrapping_add(1)).unwrap_or(1);
        guard_gen.set(next_gen);
    }

    use_effect(move || {
        let active = *guard_active.read();
        if active {
            let expected_gen = guard_gen.try_read().map(|g| *g).unwrap_or(0);
            let mut guard_active = guard_active;
            spawn_root_task(async move {
                let _ = oxidase::frame::next_frame().await;
                if alive.try_read().is_ok_and(|a| *a)
                    && guard_gen.try_read().is_ok_and(|g| *g == expected_gen)
                    && let Ok(mut guard) = guard_active.try_write()
                {
                    *guard = false;
                }
            });
        } else if was_guarded.try_read().is_ok_and(|w| *w) {
            was_guarded.set(false);
            if let Ok(cid) = id_slot.try_read() {
                clear_mount_animation_guard_inline_styles(cid.as_str());
            }
        }
    });

    use_drop(move || {
        let mut alive = alive;
        let mut guard_gen = guard_gen;
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        let next_gen = guard_gen.try_read().map(|g| g.wrapping_add(1)).unwrap_or(1);
        if let Ok(mut g) = guard_gen.try_write() {
            *g = next_gen;
        }
    });

    (*guard_active.read()).then_some(MOUNT_ANIMATION_GUARD_STYLE)
}

/// Declarative mount-open animation block cleared after 1 frame or immediate state change
/// (`bits#2209`), with teardown invalidation so unmounting mid-frame never panics (`bits#2149`).
pub fn use_mount_animation_guard(current_active: bool) -> Option<&'static str> {
    use_mount_animation_guard_for_id("", current_active)
}

/// Zero-overhead `Copy` disclosure sizing and motion handle unifying `AccordionContent` and
/// `CollapsibleContent` (`bits#2209/#2149`, `FM-COL-2`, `APM-DEC-03`).
#[derive(Clone, Copy, PartialEq)]
pub struct DisclosureSizeHandle {
    size_value: Signal<Option<DisclosureSizeValue>>,
    mounted_rev: Signal<u64>,
    guard_active: CopyValue<bool>,
    element_id: CopyValue<String>,
    is_open: CopyValue<bool>,
    needs_open_measure: CopyValue<bool>,
    last_known_size: CopyValue<Option<ElementSize>>,
    open_motion_watcher: WatcherSlot,
    presence: PresenceHandle,
    alive: CopyValue<bool>,
}

impl DisclosureSizeHandle {
    /// Returns the last measured pixel border-box size when actively measuring/animating
    /// (`None` when idle-open in `auto` mode or closed/unmounted). Subscribes the calling scope.
    pub fn size(&self) -> Option<ElementSize> {
        self.size_value().and_then(DisclosureSizeValue::measured)
    }

    /// Returns the published CSS dimension value (`Auto` while idle-open, `Measured(size)` during
    /// open/close motion, or `None` when closed and unmounted). Subscribes the calling scope.
    pub fn size_value(&self) -> Option<DisclosureSizeValue> {
        *self.size_value.read()
    }

    /// Returns `true` when the disclosure is settled in idle-open `auto` height mode.
    pub fn is_auto(&self) -> bool {
        matches!(self.size_value(), Some(DisclosureSizeValue::Auto))
    }

    /// Returns whether the declarative mount-open animation guard is currently active (`bits#2209`).
    pub fn is_mount_guard_active(&self) -> bool {
        self.guard_active.try_read().ok().is_some_and(|g| *g)
    }

    /// Returns the declarative mount-open animation block style while active (`bits#2209`).
    pub fn guard_style(&self) -> Option<&'static str> {
        self.is_mount_guard_active()
            .then_some(MOUNT_ANIMATION_GUARD_STYLE)
    }

    /// Invoked from `onmounted` on the disclosure content element.
    ///
    /// Measures natural size via `measure_auto_height` + `measure_without_animation` during open
    /// transitions while preserving idle-open `auto` height on initial `default_open` mount.
    pub fn on_mounted(&self) {
        if !self.alive.try_read().is_ok_and(|a| *a) {
            return;
        }
        let mut rev = self.mounted_rev;
        if let Ok(mut r) = rev.try_write() {
            *r = r.wrapping_add(1);
        }
        if !self.is_open.try_read().is_ok_and(|o| *o) {
            return;
        }
        let cid = self
            .element_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default();
        if cid.is_empty() {
            return;
        }
        let should_publish_measured = self.needs_open_measure.try_read().is_ok_and(|n| *n)
            || self.size_value.try_peek().is_ok_and(|cur| cur.is_none());
        if let Some(size) = measure_disclosure_natural_size(&cid)
            && (size.width > 0.0 || size.height > 0.0)
        {
            let mut cache = self.last_known_size;
            let _ = cache.try_write().map(|mut w| *w = Some(size));

            if should_publish_measured {
                let existing = self
                    .size_value
                    .try_peek()
                    .ok()
                    .and_then(|g| *g)
                    .and_then(DisclosureSizeValue::measured);
                let animating_zero_height = size.height <= 0.0
                    && existing.is_some_and(|prev| prev.height > 0.0)
                    && is_element_animating(&cid);
                if !animating_zero_height {
                    let mut sig = self.size_value;
                    sync_signal(&mut sig, Some(DisclosureSizeValue::Measured(size)));
                    let mut needs = self.needs_open_measure;
                    let _ = needs.try_write().map(|mut w| *w = false);
                }
            }
        }
    }

    /// Single motion-completion handler shared by both `ontransitionend` and `onanimationend`.
    pub fn on_motion_end(&self) {
        if !self.alive.try_read().is_ok_and(|a| *a) {
            return;
        }
        let cid = self
            .element_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default();
        if let Some(cycle) = self.presence.active_close_cycle() {
            if self.presence.transition_status().is_ending() && !is_element_animating(&cid) {
                self.presence.complete_close_cycle(cycle);
            }
        } else if self.is_open.try_read().is_ok_and(|o| *o)
            && self.presence.desired_present()
            && self.presence.transition_status().is_idle()
            && !is_element_animating(&cid)
        {
            self.open_motion_watcher.clear();
            let mut sig = self.size_value;
            sync_signal(&mut sig, Some(DisclosureSizeValue::Auto));
        }
    }
}

/// Shared zero-overhead disclosure size hook unifying `AccordionContent` and `CollapsibleContent`:
/// - declarative mount-open animation block cleared after 1 frame or immediate close (`bits#2209`),
/// - teardown invalidation preventing mid-frame panics (`bits#2149`),
/// - natural size measurement via `measure_auto_height` + `measure_without_animation` (immune to
///   `[data-starting-style] { height: 0 }`),
/// - idle-open `auto` height (`shadcn-ui/ui#10336`) with Frame 0 pixel snapshot before deferred
///   `data-ending-style` applies and mid-open reversal preservation,
/// - single `on_motion_end()` handler for both `ontransitionend` and `onanimationend`.
pub fn use_disclosure_size(
    element_id: &str,
    is_open: bool,
    presence: PresenceHandle,
) -> DisclosureSizeHandle {
    let guard_active_val = use_mount_animation_guard_for_id(element_id, is_open).is_some();
    let mut guard_active = use_hook(|| CopyValue::new(guard_active_val));
    guard_active.set(guard_active_val);

    let mut size_value = use_signal(|| is_open.then_some(DisclosureSizeValue::Auto));
    let mounted_rev = use_signal(|| 0_u64);
    let resize_watcher = use_watcher_slot();
    let open_motion_watcher = use_watcher_slot();
    let mut open_watch_seq = use_hook(|| CopyValue::new(0_u64));
    let mut element_id_slot = use_hook(|| CopyValue::new(element_id.to_owned()));
    let mut is_open_slot = use_hook(|| CopyValue::new(is_open));
    let mut was_open = use_hook(|| CopyValue::new(is_open));
    let mut needs_open_measure = use_hook(|| CopyValue::new(false));
    let mut last_known_size = use_hook(|| CopyValue::new(Option::<ElementSize>::None));
    let mut last_measured_cid = use_hook(|| CopyValue::new(element_id.to_owned()));
    let mut alive = use_hook(|| CopyValue::new(true));

    if element_id_slot
        .try_read()
        .is_ok_and(|cur| cur.as_str() != element_id)
    {
        element_id_slot.set(element_id.to_owned());
    }
    is_open_slot.set(is_open);

    // Synchronous render-time open/close transitions:
    // - `closed -> open`: arm fresh open measurement and cancel any stale open-complete watcher.
    // - `open -> closed`: cancel open-complete watcher; if idle-open (`Auto`/`None`), snapshot
    //   current `<H>px` synchronously on Frame 0 before deferred `data-ending-style` applies
    //   `height: 0` on Frame 1; if already `Measured(<H>px)` (mid-open interrupt), preserve `<H>px`.
    let prev_was_open = was_open.try_read().map(|g| *g).unwrap_or(is_open);
    if is_open && !prev_was_open {
        was_open.set(true);
        needs_open_measure.set(true);
        open_motion_watcher.clear();
    } else if !is_open && prev_was_open {
        was_open.set(false);
        needs_open_measure.set(false);
        open_motion_watcher.clear();

        let current_val = size_value.try_peek().ok().and_then(|g| *g);
        if !matches!(current_val, Some(DisclosureSizeValue::Measured(_))) {
            let snapshot = if !element_id.is_empty() {
                measure_disclosure_natural_size(element_id)
            } else {
                None
            }
            .or_else(|| last_known_size.try_read().ok().and_then(|g| *g));
            if let Some(sz) = snapshot {
                last_known_size.set(Some(sz));
                sync_signal(&mut size_value, Some(DisclosureSizeValue::Measured(sz)));
            }
        }
    }

    let cid_owned = element_id.to_owned();
    let transition_status = presence.transition_status();
    let is_present = presence.should_render();
    use_effect(use_reactive(
        (
            &is_open,
            &mounted_rev(),
            &cid_owned,
            &transition_status,
            &is_present,
        ),
        move |(open, _rev, cid, status, present)| {
            if !open {
                open_motion_watcher.clear();
                resize_watcher.clear();
                if !present {
                    sync_signal(&mut size_value, None);
                }
                return;
            }
            if cid.is_empty() {
                return;
            }

            let cid_changed = last_measured_cid
                .try_read()
                .is_ok_and(|prev| !prev.is_empty() && prev.as_str() != cid.as_str());
            let should_measure = needs_open_measure.try_read().is_ok_and(|n| *n)
                || cid_changed
                || size_value.try_peek().is_ok_and(|cur| cur.is_none());

            if should_measure
                && let Some(size) = measure_disclosure_natural_size(&cid)
                && (size.width > 0.0 || size.height > 0.0)
            {
                let existing = size_value
                    .try_peek()
                    .ok()
                    .and_then(|g| *g)
                    .and_then(DisclosureSizeValue::measured);
                let animating_zero_height = size.height <= 0.0
                    && existing.is_some_and(|prev| prev.height > 0.0)
                    && is_element_animating(&cid);
                if !animating_zero_height {
                    sync_signal(&mut size_value, Some(DisclosureSizeValue::Measured(size)));
                    last_known_size.set(Some(size));
                    last_measured_cid.set(cid.clone());
                    needs_open_measure.set(false);
                }
            }

            let is_measured = size_value
                .try_peek()
                .is_ok_and(|cur| matches!(*cur, Some(DisclosureSizeValue::Measured(_))));
            if status.is_idle() && is_measured {
                let seq = open_watch_seq
                    .try_write()
                    .map(|mut s| {
                        *s = s.wrapping_add(1).max(1);
                        *s
                    })
                    .unwrap_or(1);
                let cid_for_open = cid.clone();
                open_motion_watcher.arm_with(move |expected_gen| {
                    let cid_check = cid_for_open.clone();
                    let mut size_value = size_value;
                    start_presence_monitor(
                        &cid_for_open,
                        PresenceCloseCycleId::from_raw(seq),
                        move |event| {
                            if matches!(event, PresenceMonitorEvent::Stopped { .. }) {
                                return;
                            }
                            if !alive.try_read().is_ok_and(|a| *a)
                                || open_motion_watcher.generation() != expected_gen
                            {
                                return;
                            }
                            // Latest-open race guard: never reset to `auto` if the panel has
                            // already started closing (`useCollapsiblePanel.ts:294`).
                            if !is_open_slot.try_read().is_ok_and(|o| *o)
                                || !presence.desired_present()
                                || !presence.transition_status().is_idle()
                            {
                                return;
                            }
                            if is_element_animating(&cid_check) {
                                return;
                            }
                            sync_signal(&mut size_value, Some(DisclosureSizeValue::Auto));
                        },
                    )
                });
            } else {
                open_motion_watcher.clear();
            }

            let cid_for_watch = cid.clone();
            resize_watcher.arm_with(move |expected_gen| {
                let cid_check = cid_for_watch.clone();
                let mut last_known_size = last_known_size;
                start_resize_monitor(
                    &cid_for_watch,
                    ResizeObserverBox::BorderBox,
                    move |new_size| {
                        if !alive.try_read().is_ok_and(|a| *a)
                            || resize_watcher.generation() != expected_gen
                        {
                            return;
                        }
                        if is_element_animating(&cid_check) {
                            return;
                        }
                        if new_size.width <= 0.0 && new_size.height <= 0.0 {
                            return;
                        }
                        // Cache latest observed size without clobbering idle-open `auto` height.
                        let _ = last_known_size.try_write().map(|mut w| *w = Some(new_size));
                    },
                )
            });
        },
    ));

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        open_motion_watcher.clear();
        resize_watcher.clear();
    });

    DisclosureSizeHandle {
        size_value,
        mounted_rev,
        guard_active,
        element_id: element_id_slot,
        is_open: is_open_slot,
        needs_open_measure,
        last_known_size,
        open_motion_watcher,
        presence,
        alive,
    }
}

#[derive(Clone)]
struct StableIdCounter(Rc<Cell<u64>>);

impl StableIdCounter {
    fn next_id(&self) -> String {
        let next = self.0.get();
        self.0.set(next + 1);
        format!("monoxus-{next}")
    }
}

pub fn use_stable_id(custom_id: Option<Cow<'static, str>>) -> Cow<'static, str> {
    let counter = use_root_context(|| StableIdCounter(Rc::new(Cell::new(0))));
    let generated = use_hook(|| counter.next_id());

    custom_id.unwrap_or_else(|| Cow::Owned(generated.clone()))
}

#[cfg(test)]
#[derive(Clone, Debug, Default)]
struct StableIdGenerator {
    next: u64,
}

#[cfg(test)]
impl StableIdGenerator {
    fn with_seed(next: u64) -> Self {
        Self { next }
    }

    fn next_id(&mut self) -> String {
        let next = self.next;
        self.next += 1;
        format!("monoxus-{next}")
    }
}

#[cfg(test)]
mod tests {
    use super::{MOUNT_ANIMATION_GUARD_STYLE, StableIdGenerator, extract_inline_style_prop};

    #[test]
    fn stable_id_generation_is_deterministic() {
        let mut generator = StableIdGenerator::with_seed(7);

        assert_eq!(generator.next_id(), "monoxus-7");
        assert_eq!(generator.next_id(), "monoxus-8");
    }

    #[test]
    fn extract_inline_style_prop_picks_last_declaration_and_preserves_user_override() {
        assert_eq!(
            extract_inline_style_prop(MOUNT_ANIMATION_GUARD_STYLE, "animation-name"),
            Some("none")
        );
        assert_eq!(
            extract_inline_style_prop(MOUNT_ANIMATION_GUARD_STYLE, "transition-duration"),
            Some("0s")
        );
        let merged = format!("{MOUNT_ANIMATION_GUARD_STYLE} transition-duration: 300ms;");
        assert_eq!(
            extract_inline_style_prop(&merged, "transition-duration"),
            Some("300ms")
        );
    }
}
