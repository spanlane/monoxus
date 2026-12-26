#![allow(unused_imports)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

#[test]
fn promise_lifecycle_test() {
    let mut dom = dioxus::prelude::VirtualDom::new(dioxus::prelude::VNode::empty);
    dom.rebuild_in_place();

    // 1. Verify Success branch: Loading -> Success -> Dismissing -> Evicted
    dom.in_runtime(|| {
        TOAST_STORE.write().toasts.clear();
    });

    let result = dom.in_runtime(|| {
        block_on(async {
            let success_future = async {
                // Verify that while future is pending, toast is in Loading state
                let store = TOAST_STORE.read();
                assert_eq!(store.toasts.len(), 1, "Loading toast must be registered");
                assert_eq!(store.toasts[0].toast_type, ToastType::Loading);
                assert_eq!(store.toasts[0].title, "Saving record...");
                assert_eq!(store.toasts[0].phase, ToastPhase::Active);

                Ok::<&str, &str>("payload resolved")
            };

            toast::promise_with_options(
                success_future,
                "Saving record...",
                |data| format!("Saved: {data}"),
                |err| format!("Failed: {err}"),
                Some(ToastOptions {
                    duration: Some(Duration::from_millis(60)),
                    ..Default::default()
                }),
            )
            .await
        })
    });
    assert_eq!(result, Ok("payload resolved"));

    // Immediately after resolution: Toast is Success, Active, with remaining duration reset to 60ms
    dom.in_runtime(|| {
        let store = TOAST_STORE.read();
        assert_eq!(store.toasts.len(), 1);
        let toast = &store.toasts[0];
        assert_eq!(toast.toast_type, ToastType::Success);
        assert_eq!(toast.title, "Saved: payload resolved");
        assert_eq!(toast.phase, ToastPhase::Active);
        assert_eq!(toast.remaining_duration, Duration::from_millis(60));
    });

    // Drive VirtualDom work until the 60ms countdown expires and toast transitions to Dismissing
    let mut saw_dismissing = false;
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_millis(1500) {
        let is_dismissing = dom.in_runtime(|| {
            let store = TOAST_STORE.read();
            store
                .toasts
                .first()
                .map(|t| t.phase == ToastPhase::Dismissing)
                .unwrap_or(false)
        });
        if is_dismissing {
            saw_dismissing = true;
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(25)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(
        saw_dismissing,
        "Success-resolved promise toast must re-enter timer and transition to Dismissing upon duration expiry"
    );

    // Continue driving until TIME_BEFORE_UNMOUNT (200ms) elapses and toast is completely evicted
    let mut evicted = false;
    let start2 = std::time::Instant::now();
    while start2.elapsed() < Duration::from_millis(1500) {
        let is_empty = dom.in_runtime(|| TOAST_STORE.read().toasts.is_empty());
        if is_empty {
            evicted = true;
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(25)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(
        evicted,
        "Resolved promise toast must be evicted from TOAST_STORE after delayed unmount"
    );

    // 2. Verify Error branch: Loading -> Error -> Dismissing -> Evicted
    let err_result = dom.in_runtime(|| {
        block_on(async {
            let error_future = async {
                let store = TOAST_STORE.read();
                assert_eq!(store.toasts.len(), 1, "Loading toast must be registered");
                assert_eq!(store.toasts[0].toast_type, ToastType::Loading);
                assert_eq!(store.toasts[0].title, "Deleting record...");
                assert_eq!(store.toasts[0].phase, ToastPhase::Active);

                Err::<&str, &str>("network timeout")
            };

            toast::promise_with_options(
                error_future,
                "Deleting record...",
                |data| format!("Deleted: {data}"),
                |err| format!("Error: {err}"),
                Some(ToastOptions {
                    duration: Some(Duration::from_millis(60)),
                    ..Default::default()
                }),
            )
            .await
        })
    });
    assert_eq!(err_result, Err("network timeout"));

    dom.in_runtime(|| {
        let store = TOAST_STORE.read();
        assert_eq!(store.toasts.len(), 1);
        let toast = &store.toasts[0];
        assert_eq!(toast.toast_type, ToastType::Error);
        assert_eq!(toast.title, "Error: network timeout");
        assert_eq!(toast.phase, ToastPhase::Active);
    });

    let mut saw_error_dismissing = false;
    let start3 = std::time::Instant::now();
    while start3.elapsed() < Duration::from_millis(1500) {
        let is_dismissing = dom.in_runtime(|| {
            let store = TOAST_STORE.read();
            store
                .toasts
                .first()
                .map(|t| t.phase == ToastPhase::Dismissing)
                .unwrap_or(false)
        });
        if is_dismissing {
            saw_error_dismissing = true;
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(25)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(
        saw_error_dismissing,
        "Error-resolved promise toast must transition to Dismissing upon duration expiry"
    );

    let mut error_evicted = false;
    let start4 = std::time::Instant::now();
    while start4.elapsed() < Duration::from_millis(1500) {
        let is_empty = dom.in_runtime(|| TOAST_STORE.read().toasts.is_empty());
        if is_empty {
            error_evicted = true;
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(25)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(
        error_evicted,
        "Error-resolved promise toast must be evicted from TOAST_STORE after delayed unmount"
    );

    // 3. Verify convenience toast::promise wrapper
    dom.in_runtime(|| {
        block_on(async {
            let result = toast::promise(
                async { Ok::<i32, ()>(42) },
                "Computing...",
                |n| format!("Answer: {n}"),
                |_| "Error".into(),
            )
            .await;
            assert_eq!(result, Ok(42));
        });
        TOAST_STORE.write().toasts.clear();
    });
}

#[test]
fn custom_toast_and_viewport_automount_test() {
    let mut dom = dioxus::prelude::VirtualDom::new(AutoMountViewportComponent);
    dom.in_runtime(|| {
        // Clear existing store
        TOAST_STORE.write().toasts.clear();

        // 1. Dispatch custom toast with arbitrary RSX renderer
        let custom_id = toast::custom(
            |id| {
                dioxus::prelude::rsx! {
                    div { class: "custom-banner", "Custom Alert Body: {id.0}" }
                }
            },
            Some(ToastOptions {
                test_id: Some("custom-toast-card".to_string()),
                ..Default::default()
            }),
        );

        // 2. Dispatch standard message toast
        let standard_id = toast::message("Standard Notification", None);

        assert_eq!(TOAST_STORE.read().toasts.len(), 2);
        assert_eq!(TOAST_STORE.read().toasts[0].id, standard_id);
        assert_eq!(TOAST_STORE.read().toasts[1].id, custom_id);
    });

    // Render VirtualDom: ToastViewport auto-mounts active toasts
    dom.rebuild_in_place();

    // Verify rendered DOM elements
    dom.in_runtime(|| {
        let store = TOAST_STORE.read();
        assert_eq!(store.toasts.len(), 2);
        assert!(store.toasts[1].meta.custom_renderer.is_some());
    });
}

static AUTO_CLOSE_FIRED: AtomicBool = AtomicBool::new(false);

#[dioxus::prelude::component]
fn AutoCloseTestComponent() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    let cb = Callback::new(move |()| {
        AUTO_CLOSE_FIRED.store(true, Ordering::SeqCst);
    });

    use_hook(|| {
        TOAST_STORE.write().toasts.clear();
        let _id = toast::message(
            "Quick Expiry Toast",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(60)),
                on_auto_close: Some(cb),
                ..Default::default()
            }),
        );
    });

    let store = TOAST_STORE.read();
    rsx! {
        div { "Toasts: {store.toasts.len()}" }
    }
}

#[test]
fn on_auto_close_and_bulk_dismiss_delayed_removal_test() {
    AUTO_CLOSE_FIRED.store(false, Ordering::SeqCst);
    let mut dom = dioxus::prelude::VirtualDom::new(AutoCloseTestComponent);
    dom.rebuild_in_place();

    // 1. Wait for 50ms tick + expiration by driving VirtualDom work
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_millis(800) {
        if AUTO_CLOSE_FIRED.load(Ordering::SeqCst) {
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(25)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    assert!(
        AUTO_CLOSE_FIRED.load(Ordering::SeqCst),
        "on_auto_close callback must be triggered upon timer expiration"
    );

    // 2. Test bulk dismiss(None) schedules delayed removal for all active toasts
    dom.in_runtime(|| {
        TOAST_STORE.write().toasts.clear();
        let _id1 = toast::loading("Persistent 1", None);
        let _id2 = toast::loading("Persistent 2", None);
        assert_eq!(TOAST_STORE.read().toasts.len(), 2);

        // Calling dismiss(None) transitions all active toasts to Dismissing
        toast::dismiss(None);
        assert_eq!(TOAST_STORE.read().toasts[0].phase, ToastPhase::Dismissing);
        assert_eq!(TOAST_STORE.read().toasts[1].phase, ToastPhase::Dismissing);
    });

    // Wait past TIME_BEFORE_UNMOUNT (200ms) by driving VirtualDom work
    let start2 = std::time::Instant::now();
    while start2.elapsed() < Duration::from_millis(800) {
        let empty = dom.in_runtime(|| TOAST_STORE.read().toasts.is_empty());
        if empty {
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(25)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    // All toasts must be evicted from the store
    dom.in_runtime(|| {
        assert_eq!(
            TOAST_STORE.read().toasts.len(),
            0,
            "dismiss(None) must schedule delayed removal for all active toasts"
        );
    });
}


#[test]
fn same_id_resurrection_within_200ms_unmount_window_race_test() {
    let mut dom = VirtualDom::new(AutoMountViewportComponent);
    dom.rebuild_in_place();

    let target_id = ToastId(777);
    dom.in_runtime(|| {
        TOAST_STORE.write().toasts.clear();
        let id = toast::message(
            "Initial Notification",
            Some(ToastOptions {
                id: Some(target_id),
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        assert_eq!(id, target_id);

        // Trigger dismiss -> schedules 200ms TIME_BEFORE_UNMOUNT removal task for generation 0
        toast::dismiss(Some(target_id));
        assert_eq!(TOAST_STORE.read().toasts[0].phase, ToastPhase::Dismissing);
    });

    // Advance ~50ms (strictly inside the 200ms exit window)
    let start_wait = std::time::Instant::now();
    while start_wait.elapsed() < Duration::from_millis(50) {
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(15)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    // Resurrect the same ToastId before the 200ms timer expires
    dom.in_runtime(|| {
        let resurrected_id = toast::success(
            "Resurrected Notification",
            Some(ToastOptions {
                id: Some(target_id),
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        assert_eq!(resurrected_id, target_id);
        let store = TOAST_STORE.read();
        assert_eq!(store.toasts.len(), 1);
        assert_eq!(store.toasts[0].phase, ToastPhase::Active);
        assert_eq!(store.toasts[0].generation, 1);
    });

    // Drive well past the original 200ms unmount deadline (320ms total)
    let after_resurrect = std::time::Instant::now();
    while after_resurrect.elapsed() < Duration::from_millis(280) {
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(20)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    dom.in_runtime(|| {
        let store = TOAST_STORE.read();
        assert_eq!(
            store.toasts.len(),
            1,
            "Stale 200ms unmount timer must NOT delete a resurrected toast with the same ToastId"
        );
        assert_eq!(store.toasts[0].id, target_id);
        assert_eq!(store.toasts[0].phase, ToastPhase::Active);
        assert_eq!(store.toasts[0].title, "Resurrected Notification");
    });
}


#[cfg(feature = "native")]
#[test]
fn onanimationend_ignores_active_toast_and_evicts_only_dismissing_toast_test() {
    const ANIM_CSS: &str = r#"
        @keyframes toast-enter-fade {
            from { opacity: 0; }
            to { opacity: 1; }
        }
        @keyframes toast-exit-fade {
            from { opacity: 1; }
            to { opacity: 0; }
        }
        #monoxus-toast-viewport [role="dialog"]:not([data-ending-style]) {
            animation: toast-enter-fade 40ms linear forwards;
        }
        #monoxus-toast-viewport [role="dialog"][data-ending-style] {
            animation: toast-exit-fade 40ms linear forwards;
        }
    "#;

    #[component]
    fn EntranceAnimatedToastScenario() -> Element {
        rsx! {
            style { "{ANIM_CSS}" }
            ToastViewport {}
        }
    }

    let mut harness = blitz_test_harness::Harness::from_component(EntranceAnimatedToastScenario);
    harness.pump();

    let id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        toast::success(
            "Entrance animated toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        )
    };
    harness.pump();

    let sel = format!("#monoxus-toast-{}", id.0);
    assert!(harness.query(&sel).is_some());

    // Advance past the 40ms entrance keyframe animation and flush real AnimationEnd into Dioxus
    harness.tick(0.06);
    harness.pump();

    assert!(
        harness.query(&sel).is_some(),
        "onanimationend must NEVER evict a ToastPhase::Active toast after entrance animation"
    );
    assert_eq!(harness.attr(&sel, "data-ending-style").as_deref(), None);

    // Transition toast to Dismissing and advance past the 40ms exit keyframe animation
    // (well before any 200ms TIME_BEFORE_UNMOUNT fallback timer) -> must evict via onanimationend.
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(Some(id));
    }
    harness.pump();
    assert_eq!(harness.attr(&sel, "data-ending-style").as_deref(), Some(""));

    harness.tick(0.06);
    harness.pump();

    assert!(
        harness.query(&sel).is_none(),
        "onanimationend must evict toast once phase == ToastPhase::Dismissing"
    );
}


#[test]
fn toast_update_loading_to_success_arms_timer_and_increments_content_generation_test() {
    let mut dom = VirtualDom::new(AutoMountViewportComponent);
    dom.rebuild_in_place();

    let id = dom.in_runtime(|| {
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        toast::loading(
            "Uploading file...",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(70)),
                ..Default::default()
            }),
        )
    });

    // Loading toast must NOT auto-dismiss even after waiting longer than its 70ms duration
    let wait_loading = std::time::Instant::now();
    while wait_loading.elapsed() < Duration::from_millis(120) {
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(20)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    dom.in_runtime(|| {
        let store = TOAST_STORE.read();
        assert_eq!(store.toasts.len(), 1);
        assert_eq!(store.toasts[0].id, id);
        assert_eq!(store.toasts[0].toast_type, ToastType::Loading);
        assert_eq!(store.toasts[0].phase, ToastPhase::Active);
        assert_eq!(store.toasts[0].content_generation, 0);
    });

    // Imperative toast::update transitioning Loading -> Success updates content and arms countdown
    dom.in_runtime(|| {
        let updated = toast::update(
            id,
            ToastUpdate::new()
                .with_type(ToastType::Success)
                .with_title("Upload complete")
                .with_description("report.pdf saved"),
        );
        assert!(updated);
        let store = TOAST_STORE.read();
        let item = store.toasts.iter().find(|t| t.id == id).unwrap();
        assert_eq!(item.toast_type, ToastType::Success);
        assert_eq!(item.title, "Upload complete");
        assert_eq!(item.description.as_deref(), Some("report.pdf saved"));
        assert_eq!(item.phase, ToastPhase::Active);
        assert_eq!(item.content_generation, 1);
        assert_eq!(item.generation, 1);
        assert_eq!(item.remaining_duration, Duration::from_millis(70));
    });

    // Wait for newly armed 70ms timer to transition toast to Dismissing
    let mut saw_dismissing = false;
    let start_expire = std::time::Instant::now();
    while start_expire.elapsed() < Duration::from_millis(1200) {
        let is_dismissing = dom.in_runtime(|| {
            TOAST_STORE
                .read()
                .toasts
                .iter()
                .find(|t| t.id == id)
                .is_some_and(|t| t.phase == ToastPhase::Dismissing)
        });
        if is_dismissing {
            saw_dismissing = true;
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(20)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(
        saw_dismissing,
        "toast::update() Loading -> Success must arm auto-dismiss timer"
    );

    // Wait past TIME_BEFORE_UNMOUNT (200ms) for eviction
    let mut evicted = false;
    let start_evict = std::time::Instant::now();
    while start_evict.elapsed() < Duration::from_millis(1200) {
        if dom.in_runtime(|| TOAST_STORE.read().toasts.is_empty()) {
            evicted = true;
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(20)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }
    assert!(
        evicted,
        "Updated toast must be evicted after TIME_BEFORE_UNMOUNT"
    );

    // Scoped toaster update also works in isolation without touching default store
    dom.in_runtime(|| {
        let scoped = toast::for_toaster("update-isolated");
        let scoped_id = scoped.loading("Syncing...", None);
        assert!(TOAST_STORE.read().toasts.is_empty());
        assert!(scoped.update(
            scoped_id,
            ToastUpdate::new()
                .with_type(ToastType::Error)
                .with_title("Sync failed"),
        ));
        let scoped_toasts = scoped.toasts();
        assert_eq!(scoped_toasts.len(), 1);
        assert_eq!(scoped_toasts[0].toast_type, ToastType::Error);
        assert_eq!(scoped_toasts[0].title, "Sync failed");
        assert_eq!(scoped_toasts[0].content_generation, 1);
        assert!(TOAST_STORE.read().toasts.is_empty());
    });
}


#[test]
fn fm_t2_dismissed_pending_promise_never_reopens_and_update_with_ending_is_noop_test() {
    let mut dom = VirtualDom::new(AutoMountViewportComponent);
    dom.rebuild_in_place();

    let manager = create_toast_manager();

    // 1. Dismissing a pending promise toast before future completion must prevent reopening on resolve.
    dom.in_runtime(|| {
        block_on(async {
            let mgr = manager.clone();
            let res = manager
                .promise_options(
                    async move {
                        let pending = mgr.toasts();
                        assert_eq!(pending.len(), 1);
                        assert_eq!(pending[0].toast_type, ToastType::Loading);
                        // User closes the toast while promise is still pending
                        mgr.close(Some(pending[0].id));
                        Ok::<&str, &str>("late-result")
                    },
                    ToastPromiseState::new()
                        .with_title("Uploading...")
                        .with_timeout(Duration::from_millis(50)),
                    |val| format!("Finished: {val}"),
                    |err| format!("Failed: {err}"),
                )
                .await;
            assert_eq!(res, Ok("late-result"));
        });

        let toasts = manager.toasts();
        assert_eq!(toasts.len(), 1);
        assert_eq!(
            toasts[0].phase,
            ToastPhase::Dismissing,
            "FM-T2: Dismissed pending promise toast must stay Dismissing (never reopen on resolve)"
        );
        assert_eq!(
            toasts[0].toast_type,
            ToastType::Loading,
            "FM-T2: Dismissed pending promise toast must not mutate to Success"
        );

        // 2. update_with on a Dismissing toast must return false and NEVER invoke closure.
        let mut closure_invoked = false;
        let updated = manager.update_with(toasts[0].id, |_prev| {
            closure_invoked = true;
            ToastUpdate::new().with_title("Should not run")
        });
        assert!(
            !updated,
            "FM-T2: update_with on Dismissing toast must return false"
        );
        assert!(
            !closure_invoked,
            "FM-T2: update_with must never invoke updater closure on Dismissing toast"
        );

        // 3. promise_options must NOT inherit loading's explicit timeout when success omits timeout.
        let mgr2 = create_toast_manager();
        block_on(async {
            let res = mgr2
                .promise_options(
                    async { Ok::<&str, &str>("ok") },
                    ToastPromiseState::new()
                        .with_title("Loading")
                        .with_timeout(Duration::from_millis(123)),
                    |_v| "Completed",
                    |_e| "Errored",
                )
                .await;
            assert_eq!(res, Ok("ok"));
        });
        let settled = mgr2.toasts();
        assert_eq!(settled.len(), 1);
        assert_eq!(settled[0].toast_type, ToastType::Success);
        assert_eq!(settled[0].description.as_deref(), Some("Completed"));
        assert_eq!(
            settled[0].duration,
            Duration::from_millis(5000),
            "FM-T2: promise_options success state must use store default timeout (5000ms), never inheriting loading's 123ms timeout"
        );
    });
}


#[test]
fn fm_t8_same_id_upsert_during_dismissing_skips_old_on_remove_and_fires_new_once_test() {
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    let mut dom = VirtualDom::new(AutoMountViewportComponent);
    dom.rebuild_in_place();

    let old_removed = Arc::new(AtomicUsize::new(0));
    let new_removed = Arc::new(AtomicUsize::new(0));
    let target_id = ToastId(888);

    dom.in_scope(dioxus::core::ScopeId::ROOT, || {
        TOAST_STORE.write().toasts.clear();
        let old_counter = old_removed.clone();
        toast::message(
            "Old generation",
            Some(ToastOptions {
                id: Some(target_id),
                duration: Some(Duration::from_secs(30)),
                on_remove: Some(Callback::new(move |()| {
                    old_counter.fetch_add(1, Ordering::SeqCst);
                })),
                ..Default::default()
            }),
        );
        // Enter Dismissing phase
        toast::dismiss(Some(target_id));
        assert_eq!(TOAST_STORE.read().toasts[0].phase, ToastPhase::Dismissing);

        // Upsert same ID during Dismissing -> old toast evicted with skip_on_remove = true
        let new_counter = new_removed.clone();
        toast::success(
            "Replacement generation",
            Some(ToastOptions {
                id: Some(target_id),
                duration: Some(Duration::from_secs(30)),
                on_remove: Some(Callback::new(move |()| {
                    new_counter.fetch_add(1, Ordering::SeqCst);
                })),
                ..Default::default()
            }),
        );

        let store = TOAST_STORE.read();
        assert_eq!(store.toasts.len(), 1);
        assert_eq!(store.toasts[0].generation, 1);
        assert_eq!(store.toasts[0].phase, ToastPhase::Active);
    });

    assert_eq!(
        old_removed.load(Ordering::SeqCst),
        0,
        "FM-T8: Old ending toast's on_remove must NOT fire when replaced by same-ID upsert"
    );

    // Now dismiss the replacement toast and wait past 200ms eviction
    dom.in_runtime(|| {
        toast::dismiss(Some(target_id));
    });
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_millis(800) {
        if dom.in_runtime(|| TOAST_STORE.read().toasts.is_empty()) {
            break;
        }
        if block_on_with_timeout(dom.wait_for_work(), Duration::from_millis(20)) {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    assert_eq!(
        old_removed.load(Ordering::SeqCst),
        0,
        "FM-T8: Old toast's on_remove must remain 0 even after replacement evicts"
    );
    assert_eq!(
        new_removed.load(Ordering::SeqCst),
        1,
        "FM-T8: Replacement toast's on_remove must fire strictly once after eviction"
    );
}


#[test]
fn toast_data_custom_payload_lifecycle_test() {
    #[derive(Debug, PartialEq, Eq)]
    struct CustomPayload {
        user_id: String,
    }

    let payload: monoxus::Toast::Data = ToastData::new(CustomPayload {
        user_id: "123".to_string(),
    });
    assert_eq!(format!("{payload:?}"), "ToastData(..)");
    assert_eq!(
        payload.downcast_ref::<CustomPayload>(),
        Some(&CustomPayload {
            user_id: "123".to_string(),
        })
    );
    assert_eq!(payload.downcast_ref::<u64>(), None);

    let mut store = ToastStore::new();
    let id = store.add_toast(ToastItem::new(
        ToastId(1),
        ToastType::Default,
        "Custom toast",
        Duration::from_secs(5),
        ToastOptions::new()
            .with_id(ToastId(1))
            .with_data(CustomPayload {
                user_id: "123".to_string(),
            }),
    ));
    assert_eq!(id, ToastId(1));

    let item = ToastItem::from(store.toasts[0].clone());
    assert!(item.data().is_some());
    assert_eq!(
        item.data_ref::<CustomPayload>(),
        Some(&CustomPayload {
            user_id: "123".to_string(),
        })
    );
    assert_eq!(item.data_ref::<String>(), None);

    // Updating unrelated fields preserves existing custom data
    let outcome = store.update(id, ToastUpdate::new().with_title("Updated title"));
    assert!(outcome.updated);
    let after_title = ToastItem::from(store.toasts[0].clone());
    assert_eq!(
        after_title.data_ref::<CustomPayload>(),
        Some(&CustomPayload {
            user_id: "123".to_string(),
        })
    );

    // Upserting with same explicit ID updates custom payload
    let upsert_id = store.add_toast(ToastItem::new(
        ToastId(1),
        ToastType::Default,
        "Upserted toast",
        Duration::from_secs(5),
        ToastOptions::new()
            .with_id(ToastId(1))
            .with_data(CustomPayload {
                user_id: "456".to_string(),
            }),
    ));
    assert_eq!(upsert_id, id);
    let after_upsert = ToastItem::from(store.toasts[0].clone());
    assert_eq!(
        after_upsert.data_ref::<CustomPayload>(),
        Some(&CustomPayload {
            user_id: "456".to_string(),
        })
    );

    // ToastUpdate::with_data replaces custom payload
    let outcome = store.update(
        id,
        ToastUpdate::new().with_data(CustomPayload {
            user_id: "789".to_string(),
        }),
    );
    assert!(outcome.updated);
    let after_update = ToastItem::from(store.toasts[0].clone());
    assert_eq!(
        after_update.data_ref::<CustomPayload>(),
        Some(&CustomPayload {
            user_id: "789".to_string(),
        })
    );

    // ToastUpdate::clear_data clears custom payload
    let outcome = store.update(id, ToastUpdate::new().clear_data());
    assert!(outcome.updated);
    let after_clear = ToastItem::from(store.toasts[0].clone());
    assert!(after_clear.data().is_none());
    assert_eq!(after_clear.data_ref::<CustomPayload>(), None);

    // ToastUpdate::with_options copies options.data
    let opts = ToastOptions::new().with_data(CustomPayload {
        user_id: "999".to_string(),
    });
    let outcome = store.update(id, ToastUpdate::new().with_options(opts));
    assert!(outcome.updated);
    let after_opts = ToastItem::from(store.toasts[0].clone());
    assert_eq!(
        after_opts.data_ref::<CustomPayload>(),
        Some(&CustomPayload {
            user_id: "999".to_string(),
        })
    );
}
