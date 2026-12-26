#![allow(dead_code, unused_imports)]

use std::time::Duration;

use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;

pub(super) fn block_on<F: std::future::Future>(future: F) -> F::Output {
    use std::pin::pin;
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    fn wake(_: *const ()) {}
    fn wake_by_ref(_: *const ()) {}
    fn drop(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake_by_ref, drop);

    let raw_waker = RawWaker::new(std::ptr::null(), &VTABLE);
    let waker = unsafe { Waker::from_raw(raw_waker) };
    let mut cx = Context::from_waker(&waker);
    let mut pinned = pin!(future);
    loop {
        match pinned.as_mut().poll(&mut cx) {
            Poll::Ready(val) => return val,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

struct ThreadWaker(std::thread::Thread);
impl std::task::Wake for ThreadWaker {
    fn wake(self: std::sync::Arc<Self>) {
        self.0.unpark();
    }
    fn wake_by_ref(self: &std::sync::Arc<Self>) {
        self.0.unpark();
    }
}

pub(super) fn block_on_with_timeout<F: std::future::Future>(future: F, timeout: Duration) -> bool {
    use std::pin::pin;
    use std::task::Context;

    let waker = std::task::Waker::from(std::sync::Arc::new(ThreadWaker(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut pinned = pin!(future);
    let start = std::time::Instant::now();
    loop {
        if pinned.as_mut().poll(&mut cx).is_ready() {
            return true;
        }
        let elapsed = start.elapsed();
        if elapsed >= timeout {
            return false;
        }
        let remaining = timeout - elapsed;
        std::thread::park_timeout(remaining.min(Duration::from_millis(20)));
    }
}


#[dioxus::prelude::component]
pub(super) fn AutoMountViewportComponent() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    rsx! {
        ToastViewport {}
    }
}


#[cfg(feature = "native")]
pub(super) fn parse_translate_xy(style: &str) -> Option<(f32, f32)> {
    let start = style.find("translate(")? + "translate(".len();
    let rest = &style[start..];
    let end = rest.find(')')?;
    let inner = &rest[..end];
    let mut parts = inner.split(',');
    let x = parts
        .next()?
        .trim()
        .strip_suffix("px")?
        .parse::<f32>()
        .ok()?;
    let y = parts
        .next()?
        .trim()
        .strip_suffix("px")?
        .parse::<f32>()
        .ok()?;
    Some((x, y))
}


#[cfg(feature = "native")]
pub(super) fn visual_y_bounds(
    harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    selector: &str,
) -> (f32, f32) {
    let rect = harness.layout_rect(selector);
    (rect.y, rect.y + rect.height)
}
