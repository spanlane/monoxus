use dioxus::prelude::*;

pub use monoxus_core::foundation::shared::*;

use super::{
    browser::{
        PresenceMonitorEvent, ResizeObserverBox, is_element_animating,
        measure_disclosure_natural_size, spawn_root_task, start_presence_monitor,
        start_resize_monitor,
    },
    overlay::{PresenceCloseCycleId, PresenceHandle, WatcherSlot, use_watcher_slot},
    state::sync_signal,
};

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
    pub fn size(&self) -> Option<ElementSize> {
        self.size_value().and_then(DisclosureSizeValue::measured)
    }

    pub fn size_value(&self) -> Option<DisclosureSizeValue> {
        *self.size_value.read()
    }

    pub fn is_auto(&self) -> bool {
        matches!(self.size_value(), Some(DisclosureSizeValue::Auto))
    }

    pub fn is_mount_guard_active(&self) -> bool {
        self.guard_active.try_read().ok().is_some_and(|g| *g)
    }

    pub fn guard_style(&self) -> Option<&'static str> {
        self.is_mount_guard_active()
            .then_some(MOUNT_ANIMATION_GUARD_STYLE)
    }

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
    let current_status = presence.transition_status();
    let mut prev_transition_status = use_hook(|| CopyValue::new(current_status));
    let prev_status = prev_transition_status
        .try_read()
        .map(|g| *g)
        .unwrap_or(current_status);
    prev_transition_status.set(current_status);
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

    let prev_was_open = was_open.try_read().map(|g| *g).unwrap_or(is_open);
    if is_open && !prev_was_open {
        was_open.set(true);
        let has_measured_size = matches!(
            size_value.try_peek().ok().and_then(|g| *g),
            Some(DisclosureSizeValue::Measured(_))
        );
        if !has_measured_size
            || (current_status.is_starting()
                && !prev_status.is_ending()
                && !is_element_animating(element_id))
        {
            needs_open_measure.set(true);
        }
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
    let transition_status = current_status;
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

#[cfg(test)]
mod tests {
    use super::{MOUNT_ANIMATION_GUARD_STYLE, extract_inline_style_prop};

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

    #[cfg(feature = "native")]
    #[test]
    fn use_disclosure_size_preserves_measured_height_on_mid_exit_reopen_and_measures_fresh_or_settled() {
        use std::{cell::RefCell, rc::Rc};

        use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
        use dioxus::{core::ScopeId, prelude::*};
        use oxidase::dom::Document;

        use super::{DisclosureSizeHandle, DisclosureSizeValue, use_disclosure_size};
        use crate::foundation::overlay::{
            PresenceHandle, TransitionStatus, use_presence_with_keep_mounted,
        };

        #[derive(Props, Clone)]
        struct DisclosureTestProps {
            state_out: Rc<RefCell<Option<Signal<(bool, bool, Option<TransitionStatus>)>>>>,
            handles_out: Rc<RefCell<Option<(PresenceHandle, DisclosureSizeHandle)>>>,
        }

        impl PartialEq for DisclosureTestProps {
            fn eq(&self, other: &Self) -> bool {
                Rc::ptr_eq(&self.state_out, &other.state_out)
                    && Rc::ptr_eq(&self.handles_out, &other.handles_out)
            }
        }

        #[component]
        fn DisclosureTestHost(props: DisclosureTestProps) -> Element {
            let state = use_signal(|| (false, false, None::<TransitionStatus>));
            *props.state_out.borrow_mut() = Some(state);
            let (is_open, keep_mounted, status_override) = state();
            let presence =
                use_presence_with_keep_mounted(is_open, "disc-test-el", true, keep_mounted, None);
            if let Some(forced) = status_override {
                presence.set_transition_status_for_test(forced);
            }
            let size = use_disclosure_size("disc-test-el", is_open, presence);
            *props.handles_out.borrow_mut() = Some((presence, size));
            rsx! { div {} }
        }

        let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
        let attr = |name: &'static str, val: &str| Attribute {
            name: QualName::new(None, ns!(), LocalName::from(name)),
            value: val.to_string(),
        };

        let mut base_doc_raw = BaseDocument::new(DocumentConfig::default());
        {
            let mut vp = base_doc_raw.viewport_mut();
            vp.window_size = (800, 600);
            vp.hidpi_scale = 1.0;
        }
        let base_doc = Rc::new(RefCell::new(base_doc_raw));
        let el_node_id = {
            let mut base = base_doc.borrow_mut();
            let root_id = base.root_node().id;
            let mut mutator = base.mutate();
            let html = mutator.create_element(qname("html"), vec![]);
            let body = mutator
                .create_element(qname("body"), vec![attr("style", "margin: 0; padding: 0;")]);
            let el = mutator.create_element(
                qname("div"),
                vec![
                    attr("id", "disc-test-el"),
                    attr("style", "width: 200px; height: 120px; display: block;"),
                ],
            );
            mutator.append_children(body, &[el]);
            mutator.append_children(html, &[body]);
            mutator.append_children(root_id, &[html]);
            el
        };

        let doc = Document::from_base(base_doc.clone());
        doc.resolve(0.0);

        Document::with_current(doc.clone(), || {
            let state_out = Rc::new(RefCell::new(None));
            let handles_out = Rc::new(RefCell::new(None));
            let mut dom = VirtualDom::new_with_props(
                DisclosureTestHost,
                DisclosureTestProps {
                    state_out: Rc::clone(&state_out),
                    handles_out: Rc::clone(&handles_out),
                },
            );
            dom.rebuild_in_place();
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            let mut state_sig = state_out.borrow().expect("state signal captured");

            let flush = |dom: &mut VirtualDom| {
                dom.render_immediate(&mut dioxus::core::NoOpMutations);
                dom.render_immediate(&mut dioxus::core::NoOpMutations);
            };

            // 1. Fresh unmounted open (`size_value == None`) -> arms measurement and measures 120px.
            dom.in_scope(ScopeId::ROOT, || {
                state_sig.set((true, false, Some(TransitionStatus::Starting)));
            });
            flush(&mut dom);
            let (_, size_handle) = handles_out.borrow().expect("handles captured");
            let fresh_height = size_handle
                .size_value()
                .and_then(DisclosureSizeValue::measured)
                .map(|s| s.height)
                .expect("fresh open must measure element height");
            assert!(
                (fresh_height - 120.0).abs() < 1.0,
                "Expected fresh open height ~120.0, got {fresh_height}"
            );

            // 2. Close into mid-exit `Ending`, mutate DOM height to 200px, then reopen (`Ending -> Starting`).
            // Must NOT arm `needs_open_measure` or force `measure_without_animation`; preserves 120px.
            dom.in_scope(ScopeId::ROOT, || {
                state_sig.set((false, true, Some(TransitionStatus::Ending)));
            });
            flush(&mut dom);

            {
                let mut base = base_doc.borrow_mut();
                let mut mutator = base.mutate();
                mutator.set_attribute(
                    el_node_id,
                    QualName::new(None, ns!(), LocalName::from("style")),
                    "width: 200px; height: 200px; display: block;",
                );
            }
            doc.resolve(0.0);

            dom.in_scope(ScopeId::ROOT, || {
                state_sig.set((true, true, Some(TransitionStatus::Starting)));
            });
            flush(&mut dom);
            let (_, size_handle) = handles_out.borrow().expect("handles captured");
            assert!(
                !size_handle.needs_open_measure.try_read().is_ok_and(|n| *n),
                "mid-exit Ending -> Starting reopen must not arm needs_open_measure"
            );
            let preserved_height = size_handle
                .size_value()
                .and_then(DisclosureSizeValue::measured)
                .map(|s| s.height)
                .expect("mid-exit reopen must preserve Measured size");
            assert!(
                (preserved_height - 120.0).abs() < 1.0,
                "Expected mid-exit Ending -> Starting reopen to preserve 120.0px without re-measuring 200.0px, got {preserved_height}"
            );

            // 3. Settled `force_mount` (`keep_mounted = true`) close -> `None` -> reopen `Starting`.
            // Since `prev_status != Ending` and element is not animating, must arm measurement and
            // capture the updated 200px height.
            dom.in_scope(ScopeId::ROOT, || {
                state_sig.set((false, true, Some(TransitionStatus::None)));
            });
            flush(&mut dom);

            dom.in_scope(ScopeId::ROOT, || {
                state_sig.set((true, true, Some(TransitionStatus::Starting)));
            });
            flush(&mut dom);
            let (_, size_handle) = handles_out.borrow().expect("handles captured");
            let settled_height = size_handle
                .size_value()
                .and_then(DisclosureSizeValue::measured)
                .map(|s| s.height)
                .expect("settled force_mount reopen must measure updated height");
            assert!(
                (settled_height - 200.0).abs() < 1.0,
                "Expected settled force_mount reopen to re-measure ~200.0px, got {settled_height}"
            );
        });
    }
}
