use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, Modifiers, NamedKey};
use dioxus::prelude::*;

pub use ui_sdk::foundation::roving_focus::*;

use crate::host::{FocusRequest, HostHandle, NOOP_HOST, use_monoxus_host_or};

use super::keyboard::is_ime_composing_key;
use super::shared::CollectionRegistry;

pub fn roving_modifiers_from_keyboard(modifiers: Modifiers) -> RovingModifiers {
    RovingModifiers::new(
        modifiers.contains(Modifiers::ALT),
        modifiers.contains(Modifiers::CONTROL),
        modifiers.contains(Modifiers::META),
        modifiers.contains(Modifiers::SHIFT),
    )
}

pub fn key_to_roving_str(key: &Key) -> Option<&'static str> {
    match key {
        Key::Named(NamedKey::ArrowLeft) => Some("ArrowLeft"),
        Key::Named(NamedKey::ArrowRight) => Some("ArrowRight"),
        Key::Named(NamedKey::ArrowUp) => Some("ArrowUp"),
        Key::Named(NamedKey::ArrowDown) => Some("ArrowDown"),
        Key::Named(NamedKey::Home) => Some("Home"),
        Key::Named(NamedKey::End) => Some("End"),
        Key::Named(NamedKey::PageUp) => Some("PageUp"),
        Key::Named(NamedKey::PageDown) => Some("PageDown"),
        Key::Character(s) => match s.as_str() {
            "ArrowLeft" => Some("ArrowLeft"),
            "ArrowRight" => Some("ArrowRight"),
            "ArrowUp" => Some("ArrowUp"),
            "ArrowDown" => Some("ArrowDown"),
            "Home" => Some("Home"),
            "End" => Some("End"),
            "PageUp" => Some("PageUp"),
            "PageDown" => Some("PageDown"),
            _ => None,
        },
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RovingFocusRuntime {
    pub config: Signal<RovingFocusConfig>,
    pub registry: Signal<CollectionRegistry<String, RovingItemMeta>>,
    pub current_tab_stop: Signal<Option<String>>,
    pub root_dom_id: Signal<String>,
    host: HostHandle,
}

pub fn use_roving_focus_group_with_host(
    config: RovingFocusConfig,
    initial_tab_stop: Option<String>,
    root_dom_id: impl Into<String>,
    host: HostHandle,
) -> RovingFocusRuntime {
    let root_dom_id = root_dom_id.into();
    let runtime =
        RovingFocusRuntime::new_with_host(config, initial_tab_stop, root_dom_id.clone(), host);
    runtime.set_config(config);
    runtime.set_root_dom_id(root_dom_id);
    runtime
}

pub fn use_roving_focus_group(
    config: RovingFocusConfig,
    initial_tab_stop: Option<String>,
    root_dom_id: impl Into<String>,
) -> RovingFocusRuntime {
    let host = use_monoxus_host_or(NOOP_HOST);
    use_roving_focus_group_with_host(config, initial_tab_stop, root_dom_id, host)
}

/// Synchronously registers a roving item on first render and keeps its key/metadata
/// synchronized during render via an idempotency guard (`DIV-04`, `FM-A3`) so Pass 0
/// tab-stop resolution sees every mounted item without a frame-0 wrong-`tabindex` flash
/// and converges in `<= 2` renders with zero `AlreadyBorrowed` panic.
pub fn use_roving_focus_item(roving: RovingFocusRuntime, key: &str, meta: RovingItemMeta) {
    let tracked_key = use_hook(|| Rc::new(RefCell::new(key.to_string())));

    use_hook(|| {
        roving.register_item(key.to_string(), meta.clone());
    });

    {
        let prev_key = tracked_key.borrow().clone();
        if prev_key != key {
            roving.unregister_item(&prev_key);
            *tracked_key.borrow_mut() = key.to_string();
        }
        roving.register_item(key.to_string(), meta);
    }

    let drop_tracked = Rc::clone(&tracked_key);
    use_drop(move || {
        let curr_key = drop_tracked.borrow().clone();
        roving.unregister_item(&curr_key);
    });
}

impl RovingFocusRuntime {
    pub fn new_with_host(
        config: RovingFocusConfig,
        initial_tab_stop: Option<String>,
        root_dom_id: impl Into<String>,
        host: HostHandle,
    ) -> Self {
        let root_dom_id = root_dom_id.into();
        Self {
            config: use_signal(|| config),
            registry: use_signal(CollectionRegistry::new),
            current_tab_stop: use_signal(|| initial_tab_stop),
            root_dom_id: use_signal(|| root_dom_id),
            host,
        }
    }

    pub fn new(
        config: RovingFocusConfig,
        initial_tab_stop: Option<String>,
        root_dom_id: impl Into<String>,
    ) -> Self {
        let host = use_monoxus_host_or(NOOP_HOST);
        Self::new_with_host(config, initial_tab_stop, root_dom_id, host)
    }

    #[inline]
    pub const fn host(&self) -> HostHandle {
        self.host
    }

    #[inline]
    pub const fn with_host(mut self, host: HostHandle) -> Self {
        self.host = host;
        self
    }

    pub fn set_config(&self, next: RovingFocusConfig) {
        let mut sig = self.config;
        if sig.try_peek().is_ok_and(|cur| *cur != next)
            && let Ok(mut guard) = sig.try_write()
        {
            *guard = next;
        }
    }

    pub fn set_orientation(&self, orientation: Orientation) {
        let mut sig = self.config;
        if let Ok(current) = sig.try_peek().map(|c| *c)
            && current.orientation != orientation
            && let Ok(mut guard) = sig.try_write()
        {
            *guard = current.with_orientation(orientation);
        }
    }

    pub fn set_direction(&self, dir: Direction) {
        let mut sig = self.config;
        if let Ok(current) = sig.try_peek().map(|c| *c)
            && current.dir != dir
            && let Ok(mut guard) = sig.try_write()
        {
            *guard = current.with_direction(dir);
        }
    }

    pub fn set_loop_focus(&self, loop_focus: bool) {
        let mut sig = self.config;
        if let Ok(current) = sig.try_peek().map(|c| *c)
            && current.loop_focus != loop_focus
            && let Ok(mut guard) = sig.try_write()
        {
            *guard = current.with_loop_focus(loop_focus);
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        let mut sig = self.config;
        if let Ok(current) = sig.try_peek().map(|c| *c)
            && current.enabled != enabled
            && let Ok(mut guard) = sig.try_write()
        {
            *guard = current.with_enabled(enabled);
        }
    }

    pub fn set_root_dom_id(&self, root_dom_id: impl Into<String>) {
        let root_dom_id = root_dom_id.into();
        let mut sig = self.root_dom_id;
        if sig.try_peek().is_ok_and(|cur| *cur != root_dom_id)
            && let Ok(mut guard) = sig.try_write()
        {
            *guard = root_dom_id;
        }
    }

    pub fn register_item(&self, key: impl Into<String>, meta: RovingItemMeta) {
        let key = key.into();
        if self
            .registry
            .try_peek()
            .is_ok_and(|reg| reg.get(&key) == Some(&meta))
        {
            return;
        }
        let mut reg = self.registry;
        if let Ok(mut guard) = reg.try_write() {
            guard.register(key, meta);
        }
    }

    pub fn unregister_item(&self, key: &str) {
        let mut reg_sig = self.registry;
        if let Ok(mut reg) = reg_sig.try_write() {
            reg.unregister(&key.to_string());
        }
        let mut stop_sig = self.current_tab_stop;
        if let Ok(mut current) = stop_sig.try_write()
            && current.as_deref() == Some(key)
        {
            *current = None;
        }
    }

    pub fn item_dom_id(&self, key: &str) -> Option<String> {
        self.registry
            .read()
            .get(&key.to_string())
            .filter(|meta| !meta.dom_id.is_empty())
            .map(|meta| meta.dom_id.clone())
    }

    pub fn reorder_items(&self, ordered_keys: &[String]) {
        let mut reg_sig = self.registry;
        if let Ok(mut reg) = reg_sig.try_write() {
            reg.reorder_by_keys(ordered_keys);
        }
    }

    pub fn sync_dom_order(&self) {
        let root_id = self.root_dom_id.peek().clone();
        self.sync_dom_order_for(&root_id);
    }

    pub fn sync_dom_order_for(&self, root_element_id: &str) {
        if root_element_id.is_empty() {
            return;
        }
        let reg = self.registry.peek().clone();
        if reg.len() <= 1 {
            return;
        }
        let id_to_key: Vec<(String, String)> = reg
            .iter()
            .filter(|entry| !entry.value().dom_id.is_empty())
            .map(|entry| (entry.value().dom_id.clone(), entry.key().clone()))
            .collect();
        if id_to_key.len() <= 1 {
            return;
        }
        let candidate_refs: Vec<&str> = id_to_key.iter().map(|(id, _)| id.as_str()).collect();

        if let Some(ordered_dom_ids) = self
            .host
            .focus()
            .query_descendant_order(root_element_id, &candidate_refs)
            && !ordered_dom_ids.is_empty()
        {
            let ordered_keys: Vec<String> = ordered_dom_ids
                .into_iter()
                .filter_map(|dom_id| {
                    id_to_key
                        .iter()
                        .find(|(id, _)| id == &dom_id)
                        .map(|(_, key)| key.clone())
                })
                .collect();
            if !ordered_keys.is_empty() {
                let current_keys: Vec<String> = reg.iter().map(|e| e.key().clone()).collect();
                let mut preview = reg;
                preview.reorder_by_keys(&ordered_keys);
                let next_keys: Vec<String> = preview.iter().map(|e| e.key().clone()).collect();
                if current_keys != next_keys {
                    self.reorder_items(&ordered_keys);
                }
            }
        }
    }

    pub fn candidates(&self) -> Vec<RovingCandidate> {
        let reg = self.registry.read();
        candidates_from_registry(&reg)
    }

    pub fn resolve_tab_stop(&self) -> Option<String> {
        self.resolve_tab_stop_with(|_key, meta| meta.active)
    }

    pub fn resolve_tab_stop_with(
        &self,
        is_active: impl Fn(&str, &RovingItemMeta) -> bool,
    ) -> Option<String> {
        let current = self.current_tab_stop.read();
        let reg = self.registry.read();
        let candidates: Vec<ui_sdk::foundation::roving_focus::RovingStopCandidate> = reg
            .iter()
            .map(|entry| {
                let meta = entry.value();
                ui_sdk::foundation::roving_focus::RovingStopCandidate {
                    key: entry.key().clone(),
                    enabled: meta.enabled,
                    focusable: meta.focusable,
                    preferred: is_active(entry.key(), meta),
                }
            })
            .collect();
        ui_sdk::foundation::roving_focus::roving_stop_preserving_focusable(
            current.as_deref(),
            &candidates,
        )
    }

    pub fn tab_index_for(&self, key: &str, focusable: bool) -> i32 {
        let config = *self.config.read();
        let resolved = self.resolve_tab_stop();
        compute_tab_index(&config, key, focusable, resolved.as_deref())
    }

    pub fn tab_index_for_with(
        &self,
        key: &str,
        focusable: bool,
        is_active: impl Fn(&str, &RovingItemMeta) -> bool,
    ) -> i32 {
        let config = *self.config.read();
        let resolved = self.resolve_tab_stop_with(is_active);
        compute_tab_index(&config, key, focusable, resolved.as_deref())
    }

    pub fn set_current_tab_stop(&self, tab_stop: Option<String>) {
        let mut sig = self.current_tab_stop;
        if sig.try_peek().is_ok_and(|cur| *cur != tab_stop)
            && let Ok(mut guard) = sig.try_write()
        {
            *guard = tab_stop;
        }
    }

    pub fn handle_item_focus(&self, key: &str, focusable: bool) {
        if focusable {
            self.set_current_tab_stop(Some(key.to_string()));
        }
    }

    /// Focuses `key` via the lane's [`crate::host::FocusHost`] with an explicit [`FocusRequest`].
    pub fn focus_item_with_request(&self, key: &str, request: FocusRequest) -> bool {
        self.set_current_tab_stop(Some(key.to_string()));
        if let Some(dom_id) = self
            .registry
            .peek()
            .get(&key.to_string())
            .map(|meta| meta.dom_id.clone())
            && !dom_id.is_empty()
        {
            self.host.focus().focus_by_id(&dom_id, request);
            return true;
        }
        false
    }

    /// Focuses `key` with keyboard origin and `prevent_scroll = true`.
    pub fn focus_item(&self, key: &str) -> bool {
        self.focus_item_with_request(key, FocusRequest::keyboard().with_prevent_scroll(true))
    }

    pub fn navigate_key(
        &self,
        current_key: Option<&str>,
        key: &str,
        modifiers: RovingModifiers,
    ) -> Option<String> {
        let config = *self.config.peek();
        if !config.enabled || modifiers.any() {
            return None;
        }
        if !is_navigation_key_for_orientation(config.orientation, key) {
            return None;
        }

        self.sync_dom_order();

        let reg = self.registry.peek();
        let fallback_current = self.current_tab_stop.peek().clone();
        let effective_current = current_key.or(fallback_current.as_deref());

        resolve_next_stop_in_registry(
            &config,
            &reg,
            effective_current,
            key,
            modifiers,
            |meta| meta.focusable,
        )
    }

    pub fn handle_keydown<F>(
        &self,
        current_key: Option<&str>,
        evt: &KeyboardEvent,
        on_focused: Option<F>,
    ) -> Option<String>
    where
        F: FnOnce(&str),
    {
        let config = *self.config.peek();
        if !config.enabled || is_ime_composing_key(evt) {
            return None;
        }

        let modifiers = roving_modifiers_from_keyboard(evt.modifiers());
        if modifiers.any() {
            return None;
        }

        let event_key = evt.key();
        let key_str = key_to_roving_str(&event_key)?;
        if !is_navigation_key_for_orientation(config.orientation, key_str) {
            return None;
        }

        evt.prevent_default();
        evt.stop_propagation();

        let next_key = self.navigate_key(current_key, key_str, modifiers)?;
        self.focus_item(&next_key);
        if let Some(callback) = on_focused {
            callback(&next_key);
        }
        Some(next_key)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;

    use crate::host::{
        FocusHost, FocusOrigin, FocusRequest, HostHandle, NOOP_HOST, next_host_lane_id,
    };

    use super::{
        RovingFocusConfig, RovingFocusRuntime, RovingItemMeta, use_roving_focus_group,
        use_roving_focus_group_with_host, use_roving_focus_item,
    };

    #[component]
    fn RuntimeHarnessItem(
        roving: RovingFocusRuntime,
        item_key: String,
        active: bool,
        render_count: Rc<Cell<usize>>,
    ) -> Element {
        render_count.set(render_count.get() + 1);
        use_roving_focus_item(
            roving,
            &item_key,
            RovingItemMeta::new(format!("dom-{item_key}"), true, active),
        );
        let idx = roving.tab_index_for(&item_key, true);
        rsx! {
            button { id: "dom-{item_key}", tabindex: "{idx}", "{item_key}" }
        }
    }

    #[component]
    fn RuntimeUnmountHarness(
        mount_ctl: Rc<RefCell<Option<Signal<bool>>>>,
        observed_stop: Rc<RefCell<Option<String>>>,
        render_count: Rc<Cell<usize>>,
    ) -> Element {
        let mount_first = use_signal(|| true);
        *mount_ctl.borrow_mut() = Some(mount_first);

        let roving = use_roving_focus_group(
            RovingFocusConfig::new().with_loop_focus(true),
            Some("first".to_string()),
            "harness-root",
        );

        *observed_stop.borrow_mut() = roving.resolve_tab_stop();

        rsx! {
            div { id: "harness-root",
                if mount_first() {
                    RuntimeHarnessItem {
                        roving,
                        item_key: "first".to_string(),
                        active: false,
                        render_count: Rc::clone(&render_count),
                    }
                }
                RuntimeHarnessItem {
                    roving,
                    item_key: "second".to_string(),
                    active: true,
                    render_count: Rc::clone(&render_count),
                }
                RuntimeHarnessItem {
                    roving,
                    item_key: "third".to_string(),
                    active: false,
                    render_count: Rc::clone(&render_count),
                }
            }
        }
    }

    #[test]
    fn roving_focus_runtime_recovers_tab_stop_when_current_item_unmounts() {
        let mount_ctl: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
        let observed = Rc::new(RefCell::new(None));
        let render_count = Rc::new(Cell::new(0usize));

        let mut dom = VirtualDom::new_with_props(
            RuntimeUnmountHarness,
            RuntimeUnmountHarnessProps {
                mount_ctl: Rc::clone(&mount_ctl),
                observed_stop: Rc::clone(&observed),
                render_count: Rc::clone(&render_count),
            },
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(*observed.borrow(), Some("first".to_string()));

        let mut sig = mount_ctl.borrow().expect("signal captured");
        sig.set(false);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(*observed.borrow(), Some("second".to_string()));
    }

    #[test]
    fn fm_a3_idempotent_render_registration_converges_and_propagates_focus_request() {
        thread_local! {
            static FOCUS_CALLS: RefCell<Vec<(String, FocusRequest)>> = const { RefCell::new(Vec::new()) };
            static ORDER_QUERIES: RefCell<Vec<(String, Vec<String>)>> = const { RefCell::new(Vec::new()) };
        }

        struct RecordingFocusHost;
        impl FocusHost for RecordingFocusHost {
            fn focus_by_id(&self, id: &str, request: FocusRequest) {
                FOCUS_CALLS.with(|c| c.borrow_mut().push((id.to_owned(), request)));
            }

            fn query_descendant_order(
                &self,
                root_id: &str,
                candidate_ids: &[&str],
            ) -> Option<Vec<String>> {
                ORDER_QUERIES.with(|q| {
                    q.borrow_mut().push((
                        root_id.to_owned(),
                        candidate_ids.iter().map(|s| (*s).to_owned()).collect(),
                    ));
                });
                Some(vec!["dom-b".to_owned(), "dom-a".to_owned()])
            }

            fn is_focus_within(&self, _id: &str) -> bool {
                false
            }
        }
        static FOCUS_IMPL: RecordingFocusHost = RecordingFocusHost;

        let host = HostHandle::new(
            next_host_lane_id(),
            &FOCUS_IMPL,
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        );
        FOCUS_CALLS.with(|c| c.borrow_mut().clear());
        ORDER_QUERIES.with(|q| q.borrow_mut().clear());

        let item_renders = Rc::new(Cell::new(0usize));
        let runtime_out: Rc<RefCell<Option<RovingFocusRuntime>>> = Rc::new(RefCell::new(None));

        #[component]
        fn ConvergenceHarness(
            host: HostHandle,
            item_renders: Rc<Cell<usize>>,
            runtime_out: Rc<RefCell<Option<RovingFocusRuntime>>>,
        ) -> Element {
            let roving = use_roving_focus_group_with_host(
                RovingFocusConfig::new().with_loop_focus(true),
                None,
                "conv-root",
                host,
            );
            *runtime_out.borrow_mut() = Some(roving);
            rsx! {
                div { id: "conv-root",
                    RuntimeHarnessItem {
                        roving,
                        item_key: "a".to_string(),
                        active: false,
                        render_count: Rc::clone(&item_renders),
                    }
                    RuntimeHarnessItem {
                        roving,
                        item_key: "b".to_string(),
                        active: true,
                        render_count: Rc::clone(&item_renders),
                    }
                }
            }
        }

        let mut dom = VirtualDom::new_with_props(
            ConvergenceHarness,
            ConvergenceHarnessProps {
                host,
                item_renders: Rc::clone(&item_renders),
                runtime_out: Rc::clone(&runtime_out),
            },
        );
        dom.rebuild_in_place();
        // Initial rebuild registers 2 items (2 item renders). One settle render converges cleanly
        // with <= 2 renders per item and zero AlreadyBorrowed panic.
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let after_settle = item_renders.get();
        assert!(
            after_settle <= 4,
            "2 items must converge in <= 2 renders each (observed {after_settle})"
        );
        // Subsequent render_immediate performs 0 extra item renders (fully converged).
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(item_renders.get(), after_settle);

        let roving = runtime_out.borrow().expect("runtime captured");
        assert_eq!(roving.resolve_tab_stop().as_deref(), Some("b"));

        // Propagates both FocusOrigin and prevent_scroll through FocusHost.
        assert!(roving.focus_item("a"));
        assert!(roving.focus_item_with_request(
            "b",
            FocusRequest::programmatic().with_prevent_scroll(false)
        ));
        assert!(roving.focus_item_with_request(
            "a",
            FocusRequest::programmatic().with_prevent_scroll(true)
        ));

        FOCUS_CALLS.with(|c| {
            let calls = c.borrow();
            assert_eq!(calls.len(), 3);
            assert_eq!(
                calls[0],
                (
                    "dom-a".to_owned(),
                    FocusRequest {
                        origin: FocusOrigin::Keyboard,
                        prevent_scroll: true,
                    }
                )
            );
            assert_eq!(
                calls[1],
                (
                    "dom-b".to_owned(),
                    FocusRequest {
                        origin: FocusOrigin::Programmatic,
                        prevent_scroll: false,
                    }
                )
            );
            assert_eq!(
                calls[2],
                (
                    "dom-a".to_owned(),
                    FocusRequest {
                        origin: FocusOrigin::Programmatic,
                        prevent_scroll: true,
                    }
                )
            );
        });

        // sync_dom_order delegates to FocusHost::query_descendant_order.
        roving.sync_dom_order();
        let keys: Vec<String> = roving.candidates().into_iter().map(|c| c.key).collect();
        assert_eq!(keys, vec!["b".to_owned(), "a".to_owned()]);
    }
}
