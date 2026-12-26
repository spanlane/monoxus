#![allow(unused_imports)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

#[test]
fn timer_remaining_duration_test() {
    let mut store = ToastStore::new();
    let _id = store.add_toast(ToastItem::new(
        ToastId(1),
        ToastType::Default,
        "Countdown Toast",
        Duration::from_millis(4000),
        ToastOptions::default(),
    ));

    // Allow real time to elapse
    std::thread::sleep(Duration::from_millis(60));

    // Pause all: elapsed time must be calculated and deducted dynamically (no hardcoded seeds)
    store.pause_all();
    assert!(store.paused);
    let rem1 = store.toasts[0].remaining_duration;
    assert!(
        rem1 < Duration::from_millis(4000),
        "Remaining duration must decrease after running"
    );
    assert!(
        rem1 >= Duration::from_millis(3500),
        "Remaining duration must deduct reasonable elapsed time"
    );

    // Sleep while paused: time must NOT be deducted
    std::thread::sleep(Duration::from_millis(60));
    assert_eq!(
        store.toasts[0].remaining_duration, rem1,
        "Duration must not decrease while paused"
    );

    // Resume all
    store.resume_all();
    assert!(!store.paused);
    assert_eq!(
        store.toasts[0].remaining_duration, rem1,
        "Remaining duration preserved upon resume"
    );

    // Allow more time to elapse after resume
    std::thread::sleep(Duration::from_millis(60));
    store.pause_all();
    let rem2 = store.toasts[0].remaining_duration;
    assert!(
        rem2 < rem1,
        "Remaining duration must decrease further after second running segment"
    );
}


#[test]
fn concurrent_three_toast_countdown_and_pause_resume_test() {
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    let mut dom = VirtualDom::new(AutoMountViewportComponent);
    dom.rebuild_in_place();

    let auto_closed = Arc::new(AtomicUsize::new(0));

    // 1. Concurrent 3-toast auto-close within single-lifespan wall-clock bounds (not 3x serialized)
    let dispatch_start = std::time::Instant::now();
    dom.in_scope(dioxus::core::ScopeId::ROOT, || {
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = ToastConfig::default();
        store.set_hovered(false);
        store.set_focused(false);
        store.set_swiping(false);
        store.set_page_hidden(false);
        drop(store);

        let lifespan = Duration::from_millis(120);
        for title in ["Concurrent 1", "Concurrent 2", "Concurrent 3"] {
            let counter = auto_closed.clone();
            let cb = Callback::new(move |()| {
                counter.fetch_add(1, Ordering::SeqCst);
            });
            toast::message(
                title,
                Some(ToastOptions {
                    duration: Some(lifespan),
                    on_auto_close: Some(cb),
                    ..Default::default()
                }),
            );
        }

        let store = TOAST_STORE.read();
        assert_eq!(store.toasts.len(), 3);
        assert!(store.toasts.iter().all(|t| t.phase == ToastPhase::Active));
    });

    while dispatch_start.elapsed() < Duration::from_millis(1000) {
        let any_active = dom.in_runtime(|| TOAST_STORE.read().has_active_toasts());
        if !any_active {
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(15)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    let concurrent_elapsed = dispatch_start.elapsed();

    assert_eq!(
        auto_closed.load(Ordering::SeqCst),
        3,
        "All 3 stacked toasts must fire on_auto_close"
    );
    assert!(
        !dom.in_runtime(|| TOAST_STORE.read().has_active_toasts()),
        "All 3 stacked toasts must auto-close"
    );
    assert!(
        concurrent_elapsed >= Duration::from_millis(100)
            && concurrent_elapsed < Duration::from_millis(310),
        "3 concurrent 120ms toasts must expire within single-lifespan bounds (<310ms, not >=360ms serialized), got {concurrent_elapsed:?}"
    );

    let unmount_start = std::time::Instant::now();
    while unmount_start.elapsed() < Duration::from_millis(1000) {
        if dom.in_runtime(|| TOAST_STORE.read().toasts.is_empty()) {
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(15)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(
        dom.in_runtime(|| TOAST_STORE.read().toasts.is_empty()),
        "All 3 dismissed toasts must be evicted after TIME_BEFORE_UNMOUNT"
    );

    // 2. Pause/resume preservation across 3 concurrent stacked toasts
    auto_closed.store(0, Ordering::SeqCst);
    dom.in_scope(dioxus::core::ScopeId::ROOT, || {
        let lifespan = Duration::from_millis(160);
        for title in ["Paused 1", "Paused 2", "Paused 3"] {
            let counter = auto_closed.clone();
            let cb = Callback::new(move |()| {
                counter.fetch_add(1, Ordering::SeqCst);
            });
            toast::info(
                title,
                Some(ToastOptions {
                    duration: Some(lifespan),
                    on_auto_close: Some(cb),
                    ..Default::default()
                }),
            );
        }
    });

    let run_before_pause = std::time::Instant::now();
    while run_before_pause.elapsed() < Duration::from_millis(60) {
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(15)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    let rems_at_pause: Vec<Duration> = dom.in_runtime(|| {
        TOAST_STORE.write().set_hovered(true);
        let store = TOAST_STORE.read();
        assert!(store.paused);
        assert_eq!(store.toasts.len(), 3);
        assert!(store.toasts.iter().all(|t| t.phase == ToastPhase::Active));
        store.toasts.iter().map(|t| t.remaining_duration).collect()
    });
    for rem in &rems_at_pause {
        assert!(
            *rem < Duration::from_millis(150) && *rem > Duration::from_millis(30),
            "Expected partial remaining duration at pause, got {rem:?}"
        );
    }

    // Hold paused past full 160ms lifespan -> none may expire and remaining_duration stays frozen
    let hold_paused = std::time::Instant::now();
    while hold_paused.elapsed() < Duration::from_millis(180) {
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(20)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    dom.in_runtime(|| {
        let store = TOAST_STORE.read();
        assert_eq!(auto_closed.load(Ordering::SeqCst), 0);
        assert!(store.toasts.iter().all(|t| t.phase == ToastPhase::Active));
        let rems_during_pause: Vec<Duration> =
            store.toasts.iter().map(|t| t.remaining_duration).collect();
        assert_eq!(
            rems_during_pause, rems_at_pause,
            "Remaining durations must stay frozen while paused"
        );
    });

    // Resume and verify concurrent completion of remaining ~100ms window
    let resume_start = std::time::Instant::now();
    dom.in_runtime(|| {
        TOAST_STORE.write().set_hovered(false);
        assert!(!TOAST_STORE.read().paused);
    });
    while resume_start.elapsed() < Duration::from_millis(1000) {
        if !dom.in_runtime(|| TOAST_STORE.read().has_active_toasts()) {
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(15)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    let resume_elapsed = resume_start.elapsed();
    assert_eq!(auto_closed.load(Ordering::SeqCst), 3);
    assert!(
        resume_elapsed < Duration::from_millis(260),
        "Resumed 3-toast stack must complete remaining ~100ms concurrently (<260ms), got {resume_elapsed:?}"
    );
}


#[test]
fn fm_t1_duration_zero_is_strictly_persistent_never_auto_dismissed_test() {
    let mut dom = VirtualDom::new(AutoMountViewportComponent);
    dom.rebuild_in_place();

    let persistent_id = dom.in_runtime(|| {
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        TOAST_STORE.write().config = ToastConfig::default();
        toast::message(
            "Persistent zero-duration toast",
            Some(ToastOptions {
                duration: Some(Duration::ZERO),
                ..Default::default()
            }),
        )
    });

    // Drive VirtualDom well past 200ms — Duration::ZERO must NEVER auto-dismiss.
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_millis(240) {
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(20)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    dom.in_runtime(|| {
        let store = TOAST_STORE.read();
        assert_eq!(
            store.toasts.len(),
            1,
            "FM-T1: Duration::ZERO toast must remain mounted past 200ms"
        );
        assert_eq!(store.toasts[0].id, persistent_id);
        assert_eq!(
            store.toasts[0].phase,
            ToastPhase::Active,
            "FM-T1: Duration::ZERO toast must stay Active (never auto-dismiss)"
        );
        assert!(!store.toasts[0].has_timer());
        drop(store);
        TOAST_STORE.write().toasts.clear();
    });
}


#[test]
fn toast_provider_unmount_cancels_pending_manager_timers_test() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;
    use monoxus::Toast;

    #[derive(Clone)]
    struct SharedFlag(Arc<AtomicBool>);
    impl PartialEq for SharedFlag {
        fn eq(&self, other: &Self) -> bool {
            Arc::ptr_eq(&self.0, &other.0)
        }
    }

    #[derive(Clone, PartialEq)]
    struct HarnessProps {
        manager: ToastManager,
        show_handle: Rc<RefCell<Option<Signal<bool>>>>,
        dismissed_fired: SharedFlag,
        auto_close_fired: SharedFlag,
        remove_fired: SharedFlag,
    }

    #[component]
    fn ChildDispatcher(
        manager: ToastManager,
        dismissed_fired: SharedFlag,
        auto_close_fired: SharedFlag,
        remove_fired: SharedFlag,
    ) -> Element {
        let mut child_sig = use_signal(|| true);
        use_hook(|| {
            let dismissed = dismissed_fired.0.clone();
            let auto_close = auto_close_fired.0.clone();
            let removed = remove_fired.0.clone();
            manager.add(
                "Unmount-cancelled toast",
                Some(
                    Toast::Options::new()
                        .with_timeout(Duration::from_millis(80))
                        .with_on_dismiss(move || {
                            dismissed.store(true, Ordering::SeqCst);
                            // Intentionally call `.set(...)` on a child-owned signal:
                            // if the timer fires after unmount, this panics on a dropped signal.
                            child_sig.set(false);
                        })
                        .with_on_auto_close(move || {
                            auto_close.store(true, Ordering::SeqCst);
                        })
                        .with_on_remove(move || {
                            removed.store(true, Ordering::SeqCst);
                        }),
                ),
            );
        });
        rsx! {
            Toast::Viewport {}
        }
    }

    #[component]
    fn UnmountHarness(props: HarnessProps) -> Element {
        let show = use_signal(|| true);
        *props.show_handle.borrow_mut() = Some(show);
        rsx! {
            if show() {
                Toast::Provider {
                    toast_manager: Some(props.manager.clone()),
                    ChildDispatcher {
                        manager: props.manager.clone(),
                        dismissed_fired: props.dismissed_fired.clone(),
                        auto_close_fired: props.auto_close_fired.clone(),
                        remove_fired: props.remove_fired.clone(),
                    }
                }
            }
        }
    }

    let manager = Toast::create_manager();
    let show_handle = Rc::new(RefCell::new(None));
    let dismissed_fired = Arc::new(AtomicBool::new(false));
    let auto_close_fired = Arc::new(AtomicBool::new(false));
    let remove_fired = Arc::new(AtomicBool::new(false));

    let mut dom = VirtualDom::new_with_props(
        UnmountHarness,
        HarnessProps {
            manager: manager.clone(),
            show_handle: Rc::clone(&show_handle),
            dismissed_fired: SharedFlag(Arc::clone(&dismissed_fired)),
            auto_close_fired: SharedFlag(Arc::clone(&auto_close_fired)),
            remove_fired: SharedFlag(Arc::clone(&remove_fired)),
        },
    );
    dom.rebuild_in_place();

    // Unmount Toast::Provider before the 80ms timer fires.
    dom.in_scope(dioxus::core::ScopeId::ROOT, || {
        let mut show = show_handle.borrow().expect("show signal initialized");
        show.set(false);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    // Pump well past the 80ms timeout and unmount delay.
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_millis(240) {
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(15)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    assert!(
        !dismissed_fired.load(Ordering::SeqCst),
        "on_dismiss must not fire after Toast::Provider unmounts"
    );
    assert!(
        !auto_close_fired.load(Ordering::SeqCst),
        "on_auto_close must not fire after Toast::Provider unmounts"
    );
    assert!(
        !remove_fired.load(Ordering::SeqCst),
        "on_remove must not fire after Toast::Provider unmounts"
    );
}


#[test]
fn toast_provider_remount_same_manager_expires_new_toasts_test() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;
    use monoxus::Toast;

    #[derive(Clone, PartialEq)]
    struct RemountProps {
        manager: ToastManager,
        show_handle: Rc<RefCell<Option<Signal<bool>>>>,
    }

    #[component]
    fn RemountHarness(props: RemountProps) -> Element {
        let show = use_signal(|| true);
        *props.show_handle.borrow_mut() = Some(show);
        rsx! {
            if show() {
                Toast::Provider {
                    toast_manager: Some(props.manager.clone()),
                    Toast::Viewport {}
                }
            }
        }
    }

    let manager = Toast::create_manager();
    let show_handle = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        RemountHarness,
        RemountProps {
            manager: manager.clone(),
            show_handle: Rc::clone(&show_handle),
        },
    );
    dom.rebuild_in_place();

    // 1. Dispatch a toast under the initial provider, then unmount before expiry.
    let first_dismissed = Arc::new(AtomicBool::new(false));
    dom.in_scope(dioxus::core::ScopeId::ROOT, || {
        let flag = Arc::clone(&first_dismissed);
        manager.add(
            "Pre-unmount toast",
            Some(
                Toast::Options::new()
                    .with_timeout(Duration::from_millis(70))
                    .with_on_dismiss(move || flag.store(true, Ordering::SeqCst)),
            ),
        );
        let mut show = show_handle.borrow().expect("show signal initialized");
        show.set(false);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let unmount_wait = std::time::Instant::now();
    while unmount_wait.elapsed() < Duration::from_millis(140) {
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(15)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(
        !first_dismissed.load(Ordering::SeqCst),
        "Timer from unmounted provider must remain cancelled"
    );

    // 2. Remount a new Toast::Provider bound to the same ToastManager and add a new toast.
    dom.in_scope(dioxus::core::ScopeId::ROOT, || {
        let mut show = show_handle.borrow().expect("show signal initialized");
        show.set(true);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let remount_dismissed = Arc::new(AtomicBool::new(false));
    dom.in_scope(dioxus::core::ScopeId::ROOT, || {
        let flag = Arc::clone(&remount_dismissed);
        manager.add(
            "Post-remount toast",
            Some(
                Toast::Options::new()
                    .with_timeout(Duration::from_millis(70))
                    .with_on_dismiss(move || flag.store(true, Ordering::SeqCst)),
            ),
        );
    });

    let remount_wait = std::time::Instant::now();
    while remount_wait.elapsed() < Duration::from_millis(600) {
        if remount_dismissed.load(Ordering::SeqCst) {
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(15)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(
        remount_dismissed.load(Ordering::SeqCst),
        "Newly added toast after remounting Toast::Provider with the same ToastManager must auto-dismiss"
    );
}


#[cfg(feature = "native")]
#[test]
fn fm_t10_window_blur_pauses_and_window_focus_resumes_countdown_timers_test() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    struct CleanupGuard;
    impl Drop for CleanupGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _cleanup = CleanupGuard;
    reset_toast_watcher();

    let mut harness = mount_native_scenario(AutoMountViewportComponent);
    advance_frame(&mut harness, 0.02);

    // 1. Dispatch window blur while toast list is empty, then dispatch a short toast ->
    //    watcher must already be active and store must remain paused until window focus!
    let id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().config = ToastConfig::default();
        toast::message(
            "Blur pause toast",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(140)),
                ..Default::default()
            }),
        )
    };
    advance_frame(&mut harness, 0.03);

    // Blur window -> pauses countdown
    oxidase::dom::Document::current()
        .expect("native document active")
        .dispatch_window_blur();
    harness.pump();

    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(
            store.paused,
            "FM-T10: dispatch_window_blur must pause active toast timers"
        );
    }

    // Wait well past full 140ms lifespan while window is blurred -> toast MUST stay Active
    std::thread::sleep(Duration::from_millis(180));
    advance_frame(&mut harness, 0.02);
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert_eq!(store.toasts.len(), 1);
        assert_eq!(
            store.toasts[0].phase,
            ToastPhase::Active,
            "FM-T10: Toast must NOT auto-dismiss while window is blurred"
        );
    }

    // Focus window -> resumes countdown and expires remaining duration
    oxidase::dom::Document::current()
        .expect("native document active")
        .dispatch_window_focus();
    harness.pump();

    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(
            !TOAST_STORE.peek().paused,
            "FM-T10: dispatch_window_focus must resume paused toast timers"
        );
    }

    let wait_expire = std::time::Instant::now();
    let mut dismissed = false;
    while wait_expire.elapsed() < Duration::from_millis(900) {
        advance_frame(&mut harness, 0.02);
        let is_done = {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            TOAST_STORE
                .peek()
                .toasts
                .iter()
                .find(|t| t.id == id)
                .is_none_or(|t| t.phase == ToastPhase::Dismissing)
        };
        if is_done {
            dismissed = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    assert!(
        dismissed,
        "FM-T10: Resumed toast must expire after window focus restores countdown"
    );
}


#[cfg(feature = "native")]
mod native_timer_tests {
    use std::time::Duration;

    use crate::common::native_fixture::*;
    use crate::playground_fixtures::playground_toast;
    use dioxus::prelude::*;
    use monoxus_dom_overlays::toast::{TOAST_STORE, ToastOptions, toast};

    #[test]
    fn test_native_toast_timer_auto_close_lifecycle() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        let mut harness = mount_native_scenario(playground_toast::ToastPage);

        // a. Clean any residual toast store state within Dioxus runtime
        {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            toast::dismiss(None);
            TOAST_STORE.write().toasts.clear();
        }
        harness.pump();

        assert!(
            harness.query("#monoxus-toast-viewport").is_some(),
            "Toast viewport should be present"
        );

        // b. Dispatch short-duration toast (60ms) via toast::message
        {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            toast::message(
                "Auto-dismiss timer toast",
                Some(ToastOptions {
                    duration: Some(Duration::from_millis(60)),
                    ..Default::default()
                }),
            );
        }
        harness.pump();

        // c. Assert toast mounts active
        let toast_card_sel = "#monoxus-toast-viewport [role=\"dialog\"]";
        assert!(
            harness.query(toast_card_sel).is_some(),
            "Timer toast should mount"
        );
        assert_rect_non_empty(&harness, toast_card_sel);
        assert_eq!(
            harness.attr(toast_card_sel, "data-ending-style").as_deref(),
            None,
            "Timer toast should initially not have data-ending-style"
        );

        // d. Advance virtual frame past timer duration (60ms) and exit transition (350ms)
        advance_frame_and_pump(&mut harness, 0.1);
        advance_frame_and_pump(&mut harness, 0.35);

        // e. Assert toast is automatically evicted from DOM without any pointer interaction
        assert!(
            harness.query(toast_card_sel).is_none(),
            "Timer toast should be automatically evicted after duration expires"
        );
    }

    /// Select outside click dismissal lifecycle
    ///
    /// Verifies that clicking outside an open Select dropdown triggers outside dismissal:
    /// trigger aria-expanded collapses to "false", exit presence transition runs,
    /// and content unmounts completely from the DOM without panicking.


    #[test]
    fn test_native_toast_document_visibility_occlusion_pauses_and_resumes_timers() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        let mut harness = mount_native_scenario(playground_toast::ToastPage);
        harness.set_viewport_size(800, 1400);
        harness.pump();

        if let Some(doc) = oxidase::dom::Document::current() {
            doc.set_document_hidden(false);
        }

        let tid = {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            toast::dismiss(None);
            let mut store = TOAST_STORE.write();
            store.toasts.clear();
            store.toast_heights.clear();
            store.config = monoxus_dom_overlays::toast::ToastConfig::default();
            store.set_page_hidden(false);
            drop(store);

            toast::info(
                "Visibility occlusion timer toast",
                Some(ToastOptions {
                    duration: Some(Duration::from_millis(600)),
                    ..Default::default()
                }),
            )
        };
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.2);

        let toast_sel = format!("#monoxus-toast-{}", tid.0);
        assert_eq!(
            harness.attr(&toast_sel, "data-ending-style").as_deref(),
            None
        );
        let rem_before_hide = {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            TOAST_STORE.read().toasts[0].remaining_duration
        };
        assert!(
            rem_before_hide < Duration::from_millis(550)
                && rem_before_hide > Duration::from_millis(200),
            "Timer must tick down prior to occlusion, got {rem_before_hide:?}"
        );

        // Occlude/hide native document -> observe_visibility_change pauses store timers
        oxidase::dom::Document::current()
            .expect("native Document::current must be set")
            .set_document_hidden(true);
        harness.pump();

        {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            let store = TOAST_STORE.read();
            assert!(
                store.interaction_state.page_hidden && store.paused,
                "Document::set_document_hidden(true) must pause toast store via observe_visibility_change"
            );
        }

        // Advance 1.0s while hidden (exceeding 600ms total lifespan) -> toast must remain open
        advance_frame_and_pump(&mut harness, 0.5);
        advance_frame_and_pump(&mut harness, 0.5);

        assert_eq!(
            harness.attr(&toast_sel, "data-ending-style").as_deref(),
            None,
            "Toast must remain open while document is hidden/occluded"
        );
        {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            let rem_while_hidden = TOAST_STORE.read().toasts[0].remaining_duration;
            assert!(
                rem_before_hide.abs_diff(rem_while_hidden) <= Duration::from_millis(50),
                "Remaining duration must stay frozen while hidden (before={rem_before_hide:?}, hidden={rem_while_hidden:?})"
            );
        }

        // Restore visibility -> timer resumes and auto-closes toast
        oxidase::dom::Document::current()
            .expect("native Document::current must be set")
            .set_document_hidden(false);
        harness.pump();

        {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            let store = TOAST_STORE.read();
            assert!(
                !store.interaction_state.page_hidden && !store.paused,
                "Document::set_document_hidden(false) must resume toast store"
            );
        }

        advance_frame_and_pump(&mut harness, 0.25);
        advance_frame_and_pump(&mut harness, 0.25);

        let closed_or_unmounted = match harness.query(&toast_sel) {
            None => true,
            Some(_) => harness.attr(&toast_sel, "data-ending-style").as_deref() == Some(""),
        };
        assert!(
            closed_or_unmounted,
            "Toast must auto-close after document visibility is restored and remaining duration elapses"
        );
    }

    /// Test 17: Concurrent 3-toast countdown in `NativeTestHarness` expires all 3 stacked toasts
    /// with identical duration in the exact same virtual-frame batch (never serialized 3x).
    #[test]
    fn test_native_toast_concurrent_three_toast_countdown_same_frame_batch() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};

        let mut harness = mount_native_scenario(playground_toast::ToastPage);
        harness.set_viewport_size(800, 1400);
        harness.pump();

        if let Some(doc) = oxidase::dom::Document::current() {
            doc.set_document_hidden(false);
        }

        let auto_closed = Arc::new(AtomicUsize::new(0));
        let ids = harness.doc.vdom.in_scope(dioxus::core::ScopeId::ROOT, || {
            toast::dismiss(None);
            let mut store = TOAST_STORE.write();
            store.toasts.clear();
            store.toast_heights.clear();
            store.config = monoxus_dom_overlays::toast::ToastConfig::default();
            store.set_page_hidden(false);
            store.set_hovered(false);
            store.set_focused(false);
            store.set_swiping(false);
            drop(store);

            let lifespan = Duration::from_millis(300);
            let mut dispatched = Vec::with_capacity(3);
            for title in ["Batch Toast 1", "Batch Toast 2", "Batch Toast 3"] {
                let counter = auto_closed.clone();
                let cb = Callback::new(move |()| {
                    counter.fetch_add(1, Ordering::SeqCst);
                });
                dispatched.push(toast::info(
                    title,
                    Some(ToastOptions {
                        duration: Some(lifespan),
                        on_auto_close: Some(cb),
                        ..Default::default()
                    }),
                ));
            }
            dispatched
        });
        harness.pump();

        let sels: Vec<String> = ids
            .iter()
            .map(|tid| format!("#monoxus-toast-{}", tid.0))
            .collect();
        for sel in &sels {
            assert_eq!(
                harness.attr(sel, "data-ending-style").as_deref(),
                None,
                "Dispatched stacked toast {sel} must mount open"
            );
        }

        // Advance 150ms of the 300ms lifespan: all 3 must tick down together and remain open
        advance_frame_and_pump(&mut harness, 0.15);
        assert_eq!(auto_closed.load(Ordering::SeqCst), 0);
        for sel in &sels {
            assert_eq!(harness.attr(sel, "data-ending-style").as_deref(), None);
        }
        {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            let store = TOAST_STORE.read();
            assert_eq!(store.toasts.len(), 3);
            for item in &store.toasts {
                assert!(
                    item.remaining_duration > Duration::from_millis(100)
                        && item.remaining_duration < Duration::from_millis(200),
                    "Each concurrent toast must deduct ~150ms in parallel, got {:?}",
                    item.remaining_duration
                );
            }
        }

        // Advance 160ms (total 310ms >= 300ms): all 3 must expire in this single virtual-frame batch
        advance_frame_and_pump(&mut harness, 0.16);
        assert_eq!(
            auto_closed.load(Ordering::SeqCst),
            3,
            "All 3 stacked toasts must auto-close in the same virtual-frame batch"
        );
        {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            let store = TOAST_STORE.read();
            assert!(
                !store.has_active_toasts(),
                "Zero active toasts may remain after the single expiration frame batch"
            );
        }
        for sel in &sels {
            if harness.query(sel).is_some() {
                assert_eq!(harness.attr(sel, "data-ending-style").as_deref(), Some(""));
            }
        }

        // Advance past TIME_BEFORE_UNMOUNT (200ms): all 3 must evict together
        advance_frame_and_pump(&mut harness, 0.22);
        for sel in &sels {
            assert!(
                harness.query(sel).is_none(),
                "Toast {sel} must be evicted after unmount window"
            );
        }
        {
            let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
            assert!(TOAST_STORE.read().toasts.is_empty());
        }
    }
}
