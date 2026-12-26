use std::collections::BTreeMap;
use std::task::{RawWaker, RawWakerVTable, Waker};

use monoxus_dom_foundation::agent::{AgentHints, SnapshotValue};

pub(super) fn noop_waker() -> Waker {
    unsafe fn clone_fn(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    unsafe fn wake_fn(_: *const ()) {}
    unsafe fn wake_by_ref_fn(_: *const ()) {}
    unsafe fn drop_fn(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone_fn, wake_fn, wake_by_ref_fn, drop_fn);
    // SAFETY: No-op vtable with null data pointer; all functions are safe no-ops.
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
}

pub(super) fn args_one(key: &str, value: SnapshotValue) -> BTreeMap<String, SnapshotValue> {
    let mut map = BTreeMap::new();
    map.insert(key.to_owned(), value);
    map
}

pub(super) fn label_hint(label: &str) -> AgentHints {
    AgentHints {
        label: Some(label.to_owned()),
        ..Default::default()
    }
}
