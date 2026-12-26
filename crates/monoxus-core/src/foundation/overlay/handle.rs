use std::{
    any::{Any, TypeId},
    cell::RefCell,
    collections::{HashMap, HashSet},
    fmt,
    marker::PhantomData,
    rc::{Rc, Weak},
    sync::atomic::{AtomicU64, Ordering},
};

use dioxus::prelude::*;

static NEXT_PAYLOAD_ID: AtomicU64 = AtomicU64::new(1);

/// Marker trait describing an overlay family for [`OverlayHandle`] and [`OverlayHandleProp`].
pub trait OverlayHandleKind: Copy + 'static {
    /// Human-readable overlay component family name used in dev diagnostics.
    const KIND_NAME: &'static str;
    /// Whether `open(None)` / `open_with_payload(...)` without an anchor trigger is valid.
    const ALLOWS_TRIGGERLESS_OPEN: bool;
}

/// Marker kind for `Dialog` (and `AlertDialog`) handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DialogKind;

impl OverlayHandleKind for DialogKind {
    const KIND_NAME: &'static str = "Dialog";
    const ALLOWS_TRIGGERLESS_OPEN: bool = true;
}

/// Marker kind for `AlertDialog` handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AlertDialogKind;

impl OverlayHandleKind for AlertDialogKind {
    const KIND_NAME: &'static str = "AlertDialog";
    const ALLOWS_TRIGGERLESS_OPEN: bool = true;
}

/// Marker kind for `Popover` handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PopoverKind;

impl OverlayHandleKind for PopoverKind {
    const KIND_NAME: &'static str = "Popover";
    const ALLOWS_TRIGGERLESS_OPEN: bool = false;
}

/// Marker kind for `Tooltip` handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TooltipKind;

impl OverlayHandleKind for TooltipKind {
    const KIND_NAME: &'static str = "Tooltip";
    const ALLOWS_TRIGGERLESS_OPEN: bool = false;
}

/// Marker kind for `PreviewCard` handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PreviewCardKind;

impl OverlayHandleKind for PreviewCardKind {
    const KIND_NAME: &'static str = "PreviewCard";
    const ALLOWS_TRIGGERLESS_OPEN: bool = false;
}

/// Marker kind for `Drawer` handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DrawerKind;

impl OverlayHandleKind for DrawerKind {
    const KIND_NAME: &'static str = "Drawer";
    const ALLOWS_TRIGGERLESS_OPEN: bool = true;
}

/// Marker kind for `Menu` handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MenuKind;

impl OverlayHandleKind for MenuKind {
    const KIND_NAME: &'static str = "Menu";
    const ALLOWS_TRIGGERLESS_OPEN: bool = false;
}

type PayloadEqFn = fn(&dyn Any, &dyn Any) -> bool;

/// Type-erased payload carried by detached overlay triggers and [`OverlayHandle`].
#[derive(Clone)]
pub struct OverlayPayload {
    id: u64,
    value: Rc<dyn Any>,
    eq_fn: Option<PayloadEqFn>,
}

impl OverlayPayload {
    /// Wraps `value` in a type-erased [`OverlayPayload`] with a unique identity nonce.
    pub fn new<P: 'static>(value: P) -> Self {
        Self {
            id: NEXT_PAYLOAD_ID.fetch_add(1, Ordering::Relaxed),
            value: Rc::new(value),
            eq_fn: None,
        }
    }

    /// Wraps a `PartialEq` `value` in a type-erased [`OverlayPayload`] that compares equal
    /// by value across re-renders.
    pub fn new_eq<P: PartialEq + 'static>(value: P) -> Self {
        fn cmp<P: PartialEq + 'static>(a: &dyn Any, b: &dyn Any) -> bool {
            match (a.downcast_ref::<P>(), b.downcast_ref::<P>()) {
                (Some(lhs), Some(rhs)) => lhs == rhs,
                _ => false,
            }
        }
        Self {
            id: NEXT_PAYLOAD_ID.fetch_add(1, Ordering::Relaxed),
            value: Rc::new(value),
            eq_fn: Some(cmp::<P>),
        }
    }

    /// Returns the monotonic identity nonce for this payload instance.
    #[inline]
    pub const fn id(&self) -> u64 {
        self.id
    }

    /// Returns the [`TypeId`] of the stored concrete payload value.
    #[inline]
    pub fn type_id(&self) -> TypeId {
        (*self.value).type_id()
    }

    /// Attempts to borrow the stored payload as `&P`.
    #[inline]
    pub fn downcast_ref<P: 'static>(&self) -> Option<&P> {
        self.value.downcast_ref::<P>()
    }

    /// Attempts to clone the stored payload as `P`.
    #[inline]
    pub fn downcast_cloned<P: Clone + 'static>(&self) -> Option<P> {
        self.value.downcast_ref::<P>().cloned()
    }
}

impl PartialEq for OverlayPayload {
    fn eq(&self, other: &Self) -> bool {
        if self.id == other.id && Rc::ptr_eq(&self.value, &other.value) {
            return true;
        }
        if let Some(eq_fn) = self.eq_fn
            && self.type_id() == other.type_id()
        {
            return eq_fn(&*self.value, &*other.value);
        }
        false
    }
}

impl fmt::Debug for OverlayPayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OverlayPayload")
            .field("id", &self.id)
            .field("type_id", &self.type_id())
            .finish()
    }
}

/// Metadata registered by a detached `*Trigger` component on an overlay handle.
#[derive(Clone)]
pub struct RegisteredOverlayTrigger {
    pub id: String,
    pub mounted: Option<Rc<MountedData>>,
    pub payload: Option<OverlayPayload>,
}

impl fmt::Debug for RegisteredOverlayTrigger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegisteredOverlayTrigger")
            .field("id", &self.id)
            .field("has_mounted", &self.mounted.is_some())
            .field("has_payload", &self.payload.is_some())
            .finish()
    }
}

struct AttachedRootEntry {
    root_id: String,
    is_open: Rc<dyn Fn() -> bool>,
    set_open: Rc<dyn Fn(bool)>,
    popup_id: Option<String>,
}

struct OverlayHandleCore {
    kind_name: &'static str,
    allows_triggerless_open: bool,
    attached_roots: Vec<AttachedRootEntry>,
    has_ever_attached: bool,
    warned_detached_verbs: HashSet<&'static str>,
    triggers: HashMap<String, RegisteredOverlayTrigger>,
    active_trigger_id: Option<String>,
    payload: Option<OverlayPayload>,
    opened_without_trigger: bool,
    pending_trigger_open: bool,
    open_state: bool,
    version: u64,
    next_subscriber_id: u64,
    subscribers: Vec<(u64, Signal<u64>)>,
    runtime_signals: Vec<(Weak<dioxus::core::Runtime>, Signal<u64>)>,
}

impl OverlayHandleCore {
    fn new(kind_name: &'static str, allows_triggerless_open: bool) -> Self {
        Self {
            kind_name,
            allows_triggerless_open,
            attached_roots: Vec::new(),
            has_ever_attached: false,
            warned_detached_verbs: HashSet::new(),
            triggers: HashMap::new(),
            active_trigger_id: None,
            payload: None,
            opened_without_trigger: false,
            pending_trigger_open: false,
            open_state: false,
            version: 0,
            next_subscriber_id: 1,
            subscribers: Vec::new(),
            runtime_signals: Vec::new(),
        }
    }

    fn bump_version_and_collect_signals(&mut self) -> (u64, Vec<Signal<u64>>) {
        self.version = self.version.wrapping_add(1);
        let next_version = self.version;

        let mut live_signals =
            Vec::with_capacity(self.subscribers.len() + self.runtime_signals.len());

        self.subscribers.retain(|(_, sig)| {
            if sig.try_peek().is_ok() {
                live_signals.push(*sig);
                true
            } else {
                false
            }
        });

        self.runtime_signals.retain(|(weak_rt, sig)| {
            if weak_rt.upgrade().is_some() && sig.try_peek().is_ok() {
                live_signals.push(*sig);
                true
            } else {
                false
            }
        });

        (next_version, live_signals)
    }

    fn ensure_runtime_signal(&mut self) -> Option<Signal<u64>> {
        let cur_rt = dioxus::core::Runtime::try_current()?;
        self.runtime_signals
            .retain(|(weak_rt, sig)| weak_rt.upgrade().is_some() && sig.try_peek().is_ok());

        if let Some((_, existing)) = self
            .runtime_signals
            .iter()
            .find(|(weak_rt, _)| weak_rt.upgrade().is_some_and(|rt| Rc::ptr_eq(&rt, &cur_rt)))
        {
            return Some(*existing);
        }

        let version = self.version;
        let sig = cur_rt.in_scope(dioxus::core::ScopeId::ROOT, || Signal::new(version));
        self.runtime_signals.push((Rc::downgrade(&cur_rt), sig));
        Some(sig)
    }

    fn warn_if_never_attached(&mut self, verb: &'static str) {
        if !self.has_ever_attached && self.warned_detached_verbs.insert(verb) {
            crate::foundation::diagnostics::warn_detached_handle_action(self.kind_name, verb);
        }
    }

    fn active_root_setter(&self) -> Option<Rc<dyn Fn(bool)>> {
        self.attached_roots.last().map(|r| Rc::clone(&r.set_open))
    }

    fn active_root_is_open(&self) -> Option<Rc<dyn Fn() -> bool>> {
        self.attached_roots.last().map(|r| Rc::clone(&r.is_open))
    }
}

fn write_signals(next_version: u64, signals: Vec<Signal<u64>>) {
    for mut sig in signals {
        if let Ok(mut w) = sig.try_write() {
            *w = next_version;
        }
    }
}

/// Type-erased (payload-independent) overlay handle for a specific overlay family `K`.
pub struct AnyOverlayHandle<K> {
    core: Rc<RefCell<OverlayHandleCore>>,
    _kind: PhantomData<fn() -> K>,
}

impl<K> Clone for AnyOverlayHandle<K> {
    fn clone(&self) -> Self {
        Self {
            core: Rc::clone(&self.core),
            _kind: PhantomData,
        }
    }
}

impl<K> PartialEq for AnyOverlayHandle<K> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.core, &other.core)
    }
}

impl<K> fmt::Debug for AnyOverlayHandle<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let core = self.core.borrow();
        f.debug_struct("AnyOverlayHandle")
            .field("kind", &core.kind_name)
            .field("attached_roots", &core.attached_roots.len())
            .field("triggers", &core.triggers.len())
            .field("active_trigger_id", &core.active_trigger_id)
            .field("open_state", &core.open_state)
            .field("version", &core.version)
            .finish()
    }
}

impl<K> AnyOverlayHandle<K> {
    fn notify_subscribers(&self) {
        let (next_version, signals) = self.core.borrow_mut().bump_version_and_collect_signals();
        write_signals(next_version, signals);
    }

    fn track_reactive_read(&self) {
        let sig = self.core.borrow_mut().ensure_runtime_signal();
        if let Some(sig) = sig {
            let _ = sig.try_read();
        }
    }

    pub fn subscribe(&self) -> u64 {
        self.track_reactive_read();
        self.core.borrow().version
    }

    pub fn register_subscriber(&self, sig: Signal<u64>) -> u64 {
        let mut core = self.core.borrow_mut();
        let id = core.next_subscriber_id;
        core.next_subscriber_id = core.next_subscriber_id.saturating_add(1);
        core.subscribers.push((id, sig));
        id
    }

    pub fn unregister_subscriber(&self, subscriber_id: u64) {
        self.core
            .borrow_mut()
            .subscribers
            .retain(|(id, _)| *id != subscriber_id);
    }

    pub fn is_attached(&self) -> bool {
        !self.core.borrow().attached_roots.is_empty()
    }

    pub fn is_open(&self) -> bool {
        self.track_reactive_read();
        let reader = self.core.borrow().active_root_is_open();
        if let Some(reader) = reader {
            reader()
        } else {
            self.core.borrow().open_state
        }
    }

    pub fn active_trigger_id(&self) -> Option<String> {
        self.track_reactive_read();
        self.core.borrow().active_trigger_id.clone()
    }

    pub fn opened_without_trigger(&self) -> bool {
        self.track_reactive_read();
        self.core.borrow().opened_without_trigger
    }

    pub fn mark_trigger_open(&self) {
        self.core.borrow_mut().pending_trigger_open = true;
    }

    pub fn take_pending_trigger_open(&self) -> bool {
        std::mem::replace(&mut self.core.borrow_mut().pending_trigger_open, false)
    }

    pub fn clear_pending_trigger_open(&self) {
        self.core.borrow_mut().pending_trigger_open = false;
    }

    pub fn raw_payload(&self) -> Option<OverlayPayload> {
        self.track_reactive_read();
        self.core.borrow().payload.clone()
    }

    pub fn attach_root(
        &self,
        root_id: impl Into<String>,
        is_open: Rc<dyn Fn() -> bool>,
        set_open: Rc<dyn Fn(bool)>,
    ) {
        let root_id = root_id.into();
        let (should_warn_overlap, kind_name, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            core.has_ever_attached = true;
            if let Some(existing) = core
                .attached_roots
                .iter_mut()
                .find(|entry| entry.root_id == root_id)
            {
                existing.is_open = is_open;
                existing.set_open = set_open;
            } else {
                core.attached_roots.push(AttachedRootEntry {
                    root_id,
                    is_open,
                    set_open,
                    popup_id: None,
                });
            }
            let overlap = core.attached_roots.len() > 1;
            let kind_name = core.kind_name;
            let (v, s) = core.bump_version_and_collect_signals();
            (overlap, kind_name, v, s)
        };
        if should_warn_overlap {
            crate::foundation::diagnostics::warn_handle_overlap(kind_name);
        }
        write_signals(next_version, signals);
    }

    pub fn detach_root(&self, root_id: &str) {
        let (next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let before = core.attached_roots.len();
            core.attached_roots.retain(|entry| entry.root_id != root_id);
            if core.attached_roots.len() == before {
                return;
            }
            if core.attached_roots.is_empty() {
                core.open_state = false;
            }
            core.bump_version_and_collect_signals()
        };
        write_signals(next_version, signals);
    }

    pub fn set_root_popup_id(&self, root_id: &str, popup_id: Option<String>) {
        let (changed, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let Some(entry) = core
                .attached_roots
                .iter_mut()
                .find(|entry| entry.root_id == root_id)
            else {
                return;
            };
            if entry.popup_id == popup_id {
                (false, 0, Vec::new())
            } else {
                entry.popup_id = popup_id;
                let (v, s) = core.bump_version_and_collect_signals();
                (true, v, s)
            }
        };
        if changed {
            write_signals(next_version, signals);
        }
    }

    pub fn attached_popup_id(&self) -> Option<String> {
        self.track_reactive_read();
        self.core
            .borrow()
            .attached_roots
            .last()
            .and_then(|entry| entry.popup_id.clone())
    }

    pub fn register_trigger(
        &self,
        trigger_id: impl Into<String>,
        mounted: Option<Rc<MountedData>>,
        payload: Option<OverlayPayload>,
    ) {
        let id = trigger_id.into();
        if id.is_empty() {
            return;
        }
        let (next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let is_active = core.active_trigger_id.as_deref() == Some(id.as_str());
            let existed = core.triggers.contains_key(&id);
            let entry =
                core.triggers
                    .entry(id.clone())
                    .or_insert_with(|| RegisteredOverlayTrigger {
                        id: id.clone(),
                        mounted: None,
                        payload: None,
                    });
            if mounted.is_some() {
                entry.mounted = mounted;
            }
            let payload_changed = entry.payload != payload;
            entry.payload = payload.clone();
            if is_active && payload_changed {
                core.payload = payload;
                core.bump_version_and_collect_signals()
            } else if !existed {
                core.bump_version_and_collect_signals()
            } else {
                return;
            }
        };
        write_signals(next_version, signals);
    }

    pub fn registered_trigger_ids(&self) -> Vec<String> {
        self.core.borrow().triggers.keys().cloned().collect()
    }

    pub fn update_trigger_mounted(&self, trigger_id: &str, mounted: Option<Rc<MountedData>>) {
        if trigger_id.is_empty() {
            return;
        }
        let (should_notify, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let is_active = core.active_trigger_id.as_deref() == Some(trigger_id);
            if let Some(entry) = core.triggers.get_mut(trigger_id) {
                entry.mounted = mounted;
            } else {
                core.triggers.insert(
                    trigger_id.to_owned(),
                    RegisteredOverlayTrigger {
                        id: trigger_id.to_owned(),
                        mounted,
                        payload: None,
                    },
                );
            }
            if is_active {
                let (v, s) = core.bump_version_and_collect_signals();
                (true, v, s)
            } else {
                (false, 0, Vec::new())
            }
        };
        if should_notify {
            write_signals(next_version, signals);
        }
    }

    pub fn update_trigger_payload(&self, trigger_id: &str, payload: Option<OverlayPayload>) {
        if trigger_id.is_empty() {
            return;
        }
        let (should_notify, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let is_active = core.active_trigger_id.as_deref() == Some(trigger_id);
            let changed = if let Some(entry) = core.triggers.get_mut(trigger_id) {
                let diff = entry.payload != payload;
                entry.payload = payload.clone();
                diff
            } else {
                core.triggers.insert(
                    trigger_id.to_owned(),
                    RegisteredOverlayTrigger {
                        id: trigger_id.to_owned(),
                        mounted: None,
                        payload: payload.clone(),
                    },
                );
                true
            };
            if is_active && changed {
                core.payload = payload;
                let (v, s) = core.bump_version_and_collect_signals();
                (true, v, s)
            } else {
                (false, 0, Vec::new())
            }
        };
        if should_notify {
            write_signals(next_version, signals);
        }
    }

    pub fn unregister_trigger(&self, trigger_id: &str) {
        if trigger_id.is_empty() {
            return;
        }
        let (should_notify, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let removed = core.triggers.remove(trigger_id).is_some();
            if !removed {
                return;
            }
            let was_active = core.active_trigger_id.as_deref() == Some(trigger_id);
            if was_active && !core.open_state {
                core.active_trigger_id = None;
            }
            let (v, s) = core.bump_version_and_collect_signals();
            (true, v, s)
        };
        if should_notify {
            write_signals(next_version, signals);
        }
    }

    pub fn activate_trigger(&self, trigger_id: &str, open_if_closed: bool) -> bool {
        if trigger_id.is_empty() {
            return false;
        }
        let (setter, reader, was_open, trigger_changed, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let trigger_payload = core
                .triggers
                .get(trigger_id)
                .and_then(|entry| entry.payload.clone());
            let trigger_changed = core.active_trigger_id.as_deref() != Some(trigger_id);
            core.active_trigger_id = Some(trigger_id.to_owned());
            core.payload = trigger_payload;
            core.opened_without_trigger = false;
            if open_if_closed {
                core.pending_trigger_open = true;
            }
            let setter = core.active_root_setter();
            let reader = core.active_root_is_open();
            let was_open = core.open_state;
            let (v, s) = core.bump_version_and_collect_signals();
            (setter, reader, was_open, trigger_changed, v, s)
        };
        write_signals(next_version, signals);

        let is_currently_open = reader.as_ref().map(|r| r()).unwrap_or(was_open);
        if open_if_closed && (!is_currently_open || trigger_changed) {
            if let Some(setter) = setter {
                setter(true);
                return true;
            }
            return false;
        }
        true
    }

    pub fn sync_open_state(&self, open: bool) {
        let (changed, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            if core.open_state == open {
                (false, 0, Vec::new())
            } else {
                core.open_state = open;
                let (v, s) = core.bump_version_and_collect_signals();
                (true, v, s)
            }
        };
        if changed {
            write_signals(next_version, signals);
        }
    }

    pub fn sync_open_state_for_root(&self, root_id: &str, open: bool) {
        let (changed, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let is_top = core
                .attached_roots
                .last()
                .is_some_and(|top| top.root_id == root_id);
            if !is_top || core.open_state == open {
                (false, 0, Vec::new())
            } else {
                core.open_state = open;
                let (v, s) = core.bump_version_and_collect_signals();
                (true, v, s)
            }
        };
        if changed {
            write_signals(next_version, signals);
        }
    }

    pub fn active_trigger_mounted(&self) -> Option<Rc<MountedData>> {
        self.track_reactive_read();
        let core = self.core.borrow();
        let active_id = core.active_trigger_id.as_deref()?;
        core.triggers
            .get(active_id)
            .and_then(|entry| entry.mounted.clone())
    }

    pub fn is_opened_by_trigger(&self, trigger_id: &str) -> bool {
        if trigger_id.is_empty() {
            return false;
        }
        let open = self.is_open();
        if !open {
            return false;
        }
        let core = self.core.borrow();
        !core.opened_without_trigger && core.active_trigger_id.as_deref() == Some(trigger_id)
    }

    pub fn open(&self, trigger_id: Option<&str>) -> bool {
        let (setter, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let Some(setter) = core.active_root_setter() else {
                core.warn_if_never_attached("open");
                return false;
            };
            match trigger_id {
                Some(id) if !id.is_empty() => {
                    let Some(trigger_payload) =
                        core.triggers.get(id).map(|trigger| trigger.payload.clone())
                    else {
                        if !core.allows_triggerless_open {
                            return false;
                        }
                        core.active_trigger_id = Some(id.to_owned());
                        core.payload = None;
                        core.opened_without_trigger = false;
                        core.pending_trigger_open = false;
                        let (v, s) = core.bump_version_and_collect_signals();
                        return {
                            drop(core);
                            write_signals(v, s);
                            setter(true);
                            true
                        };
                    };
                    core.active_trigger_id = Some(id.to_owned());
                    core.payload = trigger_payload;
                    core.opened_without_trigger = false;
                    core.pending_trigger_open = false;
                }
                _ => {
                    if !core.allows_triggerless_open {
                        return false;
                    }
                    core.active_trigger_id = None;
                    core.opened_without_trigger = true;
                    core.pending_trigger_open = false;
                }
            }
            let (v, s) = core.bump_version_and_collect_signals();
            (setter, v, s)
        };
        write_signals(next_version, signals);
        setter(true);
        true
    }

    pub fn open_with_raw_payload(&self, payload: OverlayPayload) -> bool {
        let (setter, next_version, signals) = {
            let mut core = self.core.borrow_mut();
            let Some(setter) = core.active_root_setter() else {
                core.warn_if_never_attached("open_with_payload");
                return false;
            };
            core.active_trigger_id = None;
            core.opened_without_trigger = true;
            core.pending_trigger_open = false;
            core.payload = Some(payload);
            let (v, s) = core.bump_version_and_collect_signals();
            (setter, v, s)
        };
        write_signals(next_version, signals);
        setter(true);
        true
    }

    pub fn close(&self) -> bool {
        let setter = {
            let mut core = self.core.borrow_mut();
            let Some(setter) = core.active_root_setter() else {
                core.warn_if_never_attached("close");
                return false;
            };
            core.pending_trigger_open = false;
            setter
        };
        setter(false);
        self.notify_subscribers();
        true
    }
}

/// Typed detached-trigger and programmatic control handle for overlay families.
pub struct OverlayHandle<K, P = ()> {
    any: AnyOverlayHandle<K>,
    _payload: PhantomData<fn() -> P>,
}

impl<K, P> Clone for OverlayHandle<K, P> {
    fn clone(&self) -> Self {
        Self {
            any: self.any.clone(),
            _payload: PhantomData,
        }
    }
}

impl<K, P> PartialEq for OverlayHandle<K, P> {
    fn eq(&self, other: &Self) -> bool {
        self.any == other.any
    }
}

impl<K, P> fmt::Debug for OverlayHandle<K, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("OverlayHandle").field(&self.any).finish()
    }
}

impl<K: OverlayHandleKind, P> Default for OverlayHandle<K, P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: OverlayHandleKind, P> OverlayHandle<K, P> {
    pub fn new() -> Self {
        Self {
            any: AnyOverlayHandle {
                core: Rc::new(RefCell::new(OverlayHandleCore::new(
                    K::KIND_NAME,
                    K::ALLOWS_TRIGGERLESS_OPEN,
                ))),
                _kind: PhantomData,
            },
            _payload: PhantomData,
        }
    }
}

impl<K, P> OverlayHandle<K, P> {
    #[inline]
    pub fn as_any(&self) -> &AnyOverlayHandle<K> {
        &self.any
    }

    #[inline]
    pub fn into_any(self) -> AnyOverlayHandle<K> {
        self.any
    }

    #[inline]
    pub fn open(&self, trigger_id: Option<&str>) -> bool {
        self.any.open(trigger_id)
    }

    #[inline]
    pub fn close(&self) -> bool {
        self.any.close()
    }

    #[inline]
    pub fn is_open(&self) -> bool {
        self.any.is_open()
    }

    #[inline]
    pub fn is_attached(&self) -> bool {
        self.any.is_attached()
    }

    #[inline]
    pub fn active_trigger_id(&self) -> Option<String> {
        self.any.active_trigger_id()
    }

    #[inline]
    pub fn opened_without_trigger(&self) -> bool {
        self.any.opened_without_trigger()
    }

    #[inline]
    pub fn attached_popup_id(&self) -> Option<String> {
        self.any.attached_popup_id()
    }

    #[inline]
    pub fn set_root_popup_id(&self, root_id: &str, popup_id: Option<String>) {
        self.any.set_root_popup_id(root_id, popup_id);
    }
}

impl<K, P: PartialEq + 'static> OverlayHandle<K, P> {
    #[inline]
    pub fn trigger_payload(&self, value: P) -> OverlayPayload {
        OverlayPayload::new_eq(value)
    }
}

impl<K, P: 'static> OverlayHandle<K, P> {
    #[inline]
    pub fn open_with_payload(&self, payload: P) -> bool {
        self.any.open_with_raw_payload(OverlayPayload::new(payload))
    }
}

impl<K, P: Clone + 'static> OverlayHandle<K, P> {
    #[inline]
    pub fn payload(&self) -> Option<P> {
        self.any
            .raw_payload()
            .and_then(|payload| payload.downcast_cloned::<P>())
    }
}

/// Non-generic prop wrapper accepted by `*RootProps` and `*TriggerProps`.
pub struct OverlayHandleProp<K>(pub Option<AnyOverlayHandle<K>>);

impl<K> Clone for OverlayHandleProp<K> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<K> Default for OverlayHandleProp<K> {
    fn default() -> Self {
        Self(None)
    }
}

impl<K> PartialEq for OverlayHandleProp<K> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<K> fmt::Debug for OverlayHandleProp<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("OverlayHandleProp").field(&self.0).finish()
    }
}

impl<K> OverlayHandleProp<K> {
    #[inline]
    pub fn as_any(&self) -> Option<&AnyOverlayHandle<K>> {
        self.0.as_ref()
    }

    #[inline]
    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }

    #[inline]
    pub fn is_none(&self) -> bool {
        self.0.is_none()
    }
}

impl<K, P: 'static> From<OverlayHandle<K, P>> for OverlayHandleProp<K> {
    fn from(handle: OverlayHandle<K, P>) -> Self {
        Self(Some(handle.into_any()))
    }
}

impl<K, P: 'static> From<Option<OverlayHandle<K, P>>> for OverlayHandleProp<K> {
    fn from(handle: Option<OverlayHandle<K, P>>) -> Self {
        Self(handle.map(OverlayHandle::into_any))
    }
}

impl<K> From<AnyOverlayHandle<K>> for OverlayHandleProp<K> {
    fn from(handle: AnyOverlayHandle<K>) -> Self {
        Self(Some(handle))
    }
}

impl<K> From<Option<AnyOverlayHandle<K>>> for OverlayHandleProp<K> {
    fn from(handle: Option<AnyOverlayHandle<K>>) -> Self {
        Self(handle)
    }
}

pub type DialogHandle<P = ()> = OverlayHandle<DialogKind, P>;
pub type AlertDialogHandle<P = ()> = DialogHandle<P>;
pub type DrawerHandle<P = ()> = OverlayHandle<DrawerKind, P>;
pub type PopoverHandle<P = ()> = OverlayHandle<PopoverKind, P>;
pub type TooltipHandle<P = ()> = OverlayHandle<TooltipKind, P>;
pub type PreviewCardHandle<P = ()> = OverlayHandle<PreviewCardKind, P>;
pub type MenuHandle<P = ()> = OverlayHandle<MenuKind, P>;

pub type DialogHandleProp = OverlayHandleProp<DialogKind>;
pub type AlertDialogHandleProp = DialogHandleProp;
pub type DrawerHandleProp = OverlayHandleProp<DrawerKind>;
pub type PopoverHandleProp = OverlayHandleProp<PopoverKind>;
pub type TooltipHandleProp = OverlayHandleProp<TooltipKind>;
pub type PreviewCardHandleProp = OverlayHandleProp<PreviewCardKind>;
pub type MenuHandleProp = OverlayHandleProp<MenuKind>;

pub type AnyDialogHandle = AnyOverlayHandle<DialogKind>;
pub type AnyAlertDialogHandle = AnyDialogHandle;
pub type AnyDrawerHandle = AnyOverlayHandle<DrawerKind>;
pub type AnyPopoverHandle = AnyOverlayHandle<PopoverKind>;
pub type AnyTooltipHandle = AnyOverlayHandle<TooltipKind>;
pub type AnyPreviewCardHandle = AnyOverlayHandle<PreviewCardKind>;
pub type AnyMenuHandle = AnyOverlayHandle<MenuKind>;

pub fn use_overlay_handle<K: OverlayHandleKind, P: 'static>() -> OverlayHandle<K, P> {
    use_hook(OverlayHandle::<K, P>::new)
}

pub fn use_dialog_handle<P: 'static>() -> DialogHandle<P> {
    use_overlay_handle::<DialogKind, P>()
}

pub fn use_alert_dialog_handle<P: 'static>() -> AlertDialogHandle<P> {
    use_dialog_handle::<P>()
}

pub fn use_drawer_handle<P: 'static>() -> DrawerHandle<P> {
    use_overlay_handle::<DrawerKind, P>()
}

pub fn use_popover_handle<P: 'static>() -> PopoverHandle<P> {
    use_overlay_handle::<PopoverKind, P>()
}

pub fn use_tooltip_handle<P: 'static>() -> TooltipHandle<P> {
    use_overlay_handle::<TooltipKind, P>()
}

pub fn use_preview_card_handle<P: 'static>() -> PreviewCardHandle<P> {
    use_overlay_handle::<PreviewCardKind, P>()
}

pub fn use_menu_handle<P: 'static>() -> MenuHandle<P> {
    use_overlay_handle::<MenuKind, P>()
}

pub fn use_overlay_handle_version<K: 'static>(handle: Option<&AnyOverlayHandle<K>>) -> u64 {
    let version = use_signal(|| handle.map(|h| h.core.borrow().version).unwrap_or(0));
    type SubscriptionSlot<K> = Rc<RefCell<Option<(AnyOverlayHandle<K>, u64)>>>;
    let sub: SubscriptionSlot<K> = use_hook(|| Rc::new(RefCell::new(None)));

    {
        let mut slot = sub.borrow_mut();
        let needs_rebind = match (&*slot, handle) {
            (Some((prev, _)), Some(next)) => prev != next,
            (Some(_), None) | (None, Some(_)) => true,
            (None, None) => false,
        };
        if needs_rebind {
            if let Some((prev, id)) = slot.take() {
                prev.unregister_subscriber(id);
            }
            if let Some(next) = handle {
                let id = next.register_subscriber(version);
                *slot = Some((next.clone(), id));
            }
        }
    }

    let drop_sub = Rc::clone(&sub);
    use_drop(move || {
        if let Some((prev, id)) = drop_sub.borrow_mut().take() {
            prev.unregister_subscriber(id);
        }
    });

    version()
}

pub fn use_handle_version<K: 'static, P>(handle: &OverlayHandle<K, P>) -> u64 {
    use_overlay_handle_version(Some(handle.as_any()))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct ItemPayload {
        id: u32,
        name: String,
    }

    #[test]
    fn handle_prop_accepts_typed_and_option_conversions() {
        let handle = DialogHandle::<ItemPayload>::new();
        let prop_direct: DialogHandleProp = handle.clone().into();
        let prop_some: DialogHandleProp = Some(handle.clone()).into();
        let prop_none: DialogHandleProp = Option::<DialogHandle<ItemPayload>>::None.into();

        assert!(prop_direct.is_some());
        assert!(prop_some.is_some());
        assert_eq!(prop_direct, prop_some);
        assert!(prop_none.is_none());

        let alert_handle: AlertDialogHandle<ItemPayload> = handle;
        let alert_prop: AlertDialogHandleProp = alert_handle.into();
        assert_eq!(alert_prop, prop_direct);
    }

    #[test]
    fn detached_verbs_warn_once_and_lifo_overlap_warns() {
        let guard = crate::foundation::diagnostics::capture_diagnostics();
        let handle = DialogHandle::<String>::new();

        assert!(!handle.open(None));
        assert!(!handle.open(None));
        assert!(!handle.close());
        assert_eq!(guard.take().len(), 2);

        let flag = Rc::new(Cell::new(false));
        let r1 = Rc::clone(&flag);
        let s1 = Rc::clone(&flag);
        handle.as_any().attach_root(
            "r1",
            Rc::new(move || r1.get()),
            Rc::new(move |v| s1.set(v)),
        );
        let r2 = Rc::clone(&flag);
        let s2 = Rc::clone(&flag);
        handle.as_any().attach_root(
            "r2",
            Rc::new(move || r2.get()),
            Rc::new(move |v| s2.set(v)),
        );
        assert_eq!(guard.take().len(), 1);
    }

    #[test]
    fn drawer_handle_allows_triggerless_open_and_tracks_payload() {
        assert_eq!(DrawerKind::KIND_NAME, "Drawer");
        const { assert!(DrawerKind::ALLOWS_TRIGGERLESS_OPEN); }

        let handle = DrawerHandle::<ItemPayload>::new();
        let prop: DrawerHandleProp = handle.clone().into();
        assert!(prop.is_some());

        let open_flag = Rc::new(Cell::new(false));
        let r = Rc::clone(&open_flag);
        let s = Rc::clone(&open_flag);
        handle.as_any().attach_root(
            "drawer-root",
            Rc::new(move || r.get()),
            Rc::new(move |v| s.set(v)),
        );

        let payload = ItemPayload {
            id: 7,
            name: "alpha".to_owned(),
        };
        assert!(handle.open_with_payload(payload.clone()));
        assert!(open_flag.get());
        assert!(handle.is_open());
        assert!(handle.opened_without_trigger());
        assert_eq!(handle.active_trigger_id(), None);
        assert_eq!(handle.payload(), Some(payload));

        assert!(handle.close());
        assert!(!open_flag.get());

        assert!(handle.open(None));
        assert!(open_flag.get());
        assert!(handle.opened_without_trigger());
    }

    #[test]
    fn root_popup_id_tracks_lifo_stack_and_deduplicates_updates() {
        let handle = DrawerHandle::<()>::new();
        assert_eq!(handle.attached_popup_id(), None);

        let flag1 = Rc::new(Cell::new(false));
        let r1 = Rc::clone(&flag1);
        let s1 = Rc::clone(&flag1);
        handle.as_any().attach_root(
            "r1",
            Rc::new(move || r1.get()),
            Rc::new(move |v| s1.set(v)),
        );
        assert_eq!(handle.attached_popup_id(), None);

        let v_before = handle.as_any().subscribe();
        handle.set_root_popup_id("r1", Some("popup-1".to_owned()));
        let v_after_set = handle.as_any().subscribe();
        assert!(v_after_set > v_before);
        assert_eq!(handle.attached_popup_id().as_deref(), Some("popup-1"));

        // Setting the identical popup_id must be a no-op (no version bump).
        handle.set_root_popup_id("r1", Some("popup-1".to_owned()));
        assert_eq!(handle.as_any().subscribe(), v_after_set);

        // Setting popup_id on an unknown root must be a no-op.
        handle.set_root_popup_id("unknown-root", Some("popup-x".to_owned()));
        assert_eq!(handle.as_any().subscribe(), v_after_set);

        // Attaching a second root pushes onto the LIFO stack with popup_id = None.
        let flag2 = Rc::new(Cell::new(false));
        let r2 = Rc::clone(&flag2);
        let s2 = Rc::clone(&flag2);
        handle.as_any().attach_root(
            "r2",
            Rc::new(move || r2.get()),
            Rc::new(move |v| s2.set(v)),
        );
        assert_eq!(handle.attached_popup_id(), None);

        handle.set_root_popup_id("r2", Some("popup-2".to_owned()));
        assert_eq!(handle.attached_popup_id().as_deref(), Some("popup-2"));

        // Detaching top root restores previous root's popup_id.
        handle.as_any().detach_root("r2");
        assert_eq!(handle.attached_popup_id().as_deref(), Some("popup-1"));

        // Clearing popup_id updates and notifies once.
        let v_before_clear = handle.as_any().subscribe();
        handle.set_root_popup_id("r1", None);
        assert!(handle.as_any().subscribe() > v_before_clear);
        assert_eq!(handle.attached_popup_id(), None);
    }

    #[test]
    fn menu_handle_requires_registered_trigger_and_tracks_payload() {
        assert_eq!(MenuKind::KIND_NAME, "Menu");
        const { assert!(!MenuKind::ALLOWS_TRIGGERLESS_OPEN); }

        let handle = MenuHandle::<ItemPayload>::new();
        let prop: MenuHandleProp = handle.clone().into();
        assert!(prop.is_some());

        let open_flag = Rc::new(Cell::new(false));
        let r = Rc::clone(&open_flag);
        let s = Rc::clone(&open_flag);
        handle.as_any().attach_root(
            "menu-root",
            Rc::new(move || r.get()),
            Rc::new(move |v| s.set(v)),
        );

        assert!(!handle.open(None));
        assert!(!handle.open(Some("missing-trigger")));
        assert!(!open_flag.get());

        let payload = ItemPayload {
            id: 42,
            name: "edit".to_owned(),
        };
        handle.as_any().register_trigger(
            "menu-trig-1",
            None,
            Some(handle.trigger_payload(payload.clone())),
        );
        assert!(handle.open(Some("menu-trig-1")));
        assert!(open_flag.get());
        assert_eq!(handle.active_trigger_id().as_deref(), Some("menu-trig-1"));
        assert_eq!(handle.payload(), Some(payload));

        assert!(handle.close());
        assert!(!open_flag.get());
    }

    #[test]
    fn activate_trigger_tracks_pending_trigger_open_and_notifies_on_switch_while_open() {
        let handle = PopoverHandle::<()>::new();
        let open_flag = Rc::new(Cell::new(false));
        let set_true_calls = Rc::new(Cell::new(0_usize));
        let r = Rc::clone(&open_flag);
        let s = Rc::clone(&open_flag);
        let calls = Rc::clone(&set_true_calls);
        handle.as_any().attach_root(
            "pop-root",
            Rc::new(move || r.get()),
            Rc::new(move |v| {
                s.set(v);
                if v {
                    calls.set(calls.get() + 1);
                }
            }),
        );
        handle.as_any().register_trigger("trig-1", None, None);
        handle.as_any().register_trigger("trig-2", None, None);

        // Programmatic sync (`open_if_closed == false`) must NEVER set pending_trigger_open.
        assert!(handle.as_any().activate_trigger("trig-1", false));
        assert!(!handle.as_any().take_pending_trigger_open());
        assert_eq!(set_true_calls.get(), 0);

        // User trigger open (`open_if_closed == true`) sets pending_trigger_open and opens.
        assert!(handle.as_any().activate_trigger("trig-1", true));
        assert!(handle.as_any().take_pending_trigger_open());
        assert!(!handle.as_any().take_pending_trigger_open());
        assert!(open_flag.get());
        assert_eq!(set_true_calls.get(), 1);

        // Switching to a different trigger while already open sets pending_trigger_open
        // and notifies `setter(true)` again so controlled roots update `trigger_id`.
        assert!(handle.as_any().activate_trigger("trig-2", true));
        assert!(handle.as_any().take_pending_trigger_open());
        assert_eq!(handle.active_trigger_id().as_deref(), Some("trig-2"));
        assert_eq!(set_true_calls.get(), 2);

        // Re-activating the same trigger while already open does not spam `setter(true)`.
        assert!(handle.as_any().activate_trigger("trig-2", true));
        assert!(handle.as_any().take_pending_trigger_open());
        assert_eq!(set_true_calls.get(), 2);
    }
}
