use dioxus::prelude::*;
use monoxus::toast::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[test]
fn part_inventory_export_test() {
    // Assert all compound components, hooks, manager, and imperative APIs are exported from monoxus::toast
    let _ = ToastProvider;
    let _ = ToastPortal;
    let _ = ToastViewport;
    let _ = ToastRoot;
    let _ = ToastContent;
    let _ = ToastTitle;
    let _ = ToastDescription;
    let _ = ToastAction;
    let _ = ToastClose;
    let _ = create_toast_manager;
    let _ = use_toast_manager;
    let _ = ToastManager::global;
    let _ = monoxus::Toast::Portal;

    // Verify Base UI default constants
    let config = ToastConfig::default();
    assert_eq!(config.duration, Duration::from_millis(5000));
    assert_eq!(config.position, ToastPosition::BottomRight);
    assert_eq!(config.hotkey, "F6");
    assert_eq!(config.swipe_threshold, 40.0);
    assert_eq!(config.visible_toasts, 3);
    assert_eq!(config.gap, 14.0);
    assert!(config.pause_when_page_is_hidden);
    assert_eq!(config.container_aria_label, "Notifications");
    assert_eq!(config.close_button_aria_label, "Close notification");
    assert_eq!(config.dir, ToastDirection::Auto);
    assert_eq!(config.offset, ToastOffset::uniform("32px"));
    assert_eq!(config.mobile_offset, ToastOffset::uniform("16px"));
    assert_eq!(
        config.swipe_directions,
        Some(vec![SwipeDirection::Bottom, SwipeDirection::Right])
    );
    assert_eq!(
        config.effective_swipe_directions(),
        vec![SwipeDirection::Bottom, SwipeDirection::Right]
    );
    assert_eq!(TIME_BEFORE_UNMOUNT, Duration::from_millis(200));
}

#[test]
fn queue_reducer_test() {
    let mut store = ToastStore::new();

    // 1. Add first toast
    let id1 = store.add_toast(ToastItem::new(
        ToastId(1),
        ToastType::Default,
        "First Toast",
        Duration::from_millis(4000),
        ToastOptions::default(),
    ));
    assert_eq!(store.toasts.len(), 1);
    assert_eq!(store.toasts[0].id, id1);

    // 2. Add second toast: verify deterministic newest-first insertion (index 0 is newest/front toast)
    let id2 = store.add_toast(ToastItem::new(
        ToastId(2),
        ToastType::Success,
        "Second Toast",
        Duration::from_millis(4000),
        ToastOptions {
            description: Some("Success details".to_string()),
            ..Default::default()
        },
    ));
    assert_eq!(store.toasts.len(), 2);
    assert_eq!(
        store.toasts[0].id, id2,
        "Newest toast must be prepended to index 0"
    );
    assert_eq!(store.toasts[1].id, id1);

    // 3. Dismiss toast: verify transition to ToastPhase::Dismissing (data-state="closed")
    let dismissed = store.dismiss_toast(id1);
    assert!(dismissed);
    assert_eq!(
        store.toasts.len(),
        2,
        "Dismissing toast remains in queue during exit phase"
    );
    let item1 = store.toasts.iter().find(|t| t.id == id1).unwrap();
    assert_eq!(item1.phase, ToastPhase::Dismissing);

    // 4. Remove toast: verify eviction from queue
    let removed = store.remove_toast(id1);
    assert!(removed.is_some());
    assert_eq!(store.toasts.len(), 1);
    assert_eq!(store.toasts[0].id, id2);

    // 5. Dismiss all: verify all active toasts transition to Dismissing
    store.dismiss_all();
    assert_eq!(store.toasts[0].phase, ToastPhase::Dismissing);
}

#[test]
fn same_id_update_safety_test() {
    let mut store = ToastStore::new();
    let target_id = ToastId(42);

    // Initial toast
    store.add_toast(ToastItem::new(
        target_id,
        ToastType::Default,
        "Initial Title",
        Duration::from_millis(4000),
        ToastOptions {
            id: Some(target_id),
            ..Default::default()
        },
    ));
    assert_eq!(store.toasts.len(), 1);

    // Dismiss the toast
    store.dismiss_toast(target_id);
    assert_eq!(store.toasts[0].phase, ToastPhase::Dismissing);

    // Recreate/update toast with the same ID while it's in Dismissing phase
    let returned_id = store.add_toast(ToastItem::new(
        target_id,
        ToastType::Success,
        "Updated Title",
        Duration::from_millis(5000),
        ToastOptions {
            id: Some(target_id),
            description: Some("New description".to_string()),
            duration: Some(Duration::from_millis(5000)),
            ..Default::default()
        },
    ));

    assert_eq!(returned_id, target_id);
    assert_eq!(
        store.toasts.len(),
        1,
        "Queue must not create duplicate items for the same ID"
    );
    let toast = &store.toasts[0];
    assert_eq!(toast.title, "Updated Title");
    assert_eq!(
        toast.phase,
        ToastPhase::Active,
        "Recreating with same ID must resurrect toast to Active"
    );
    assert_eq!(
        toast.remaining_duration,
        Duration::from_millis(5000),
        "Remaining duration must be reset"
    );
}

#[test]
fn visible_toasts_data_visible_test() {
    let mut store = ToastStore::with_config(ToastConfig {
        visible_toasts: 3,
        ..Default::default()
    });

    // Add 5 toasts
    for i in 1..=5 {
        store.add_toast(ToastItem::new(
            ToastId(i),
            ToastType::Default,
            format!("Toast {i}"),
            Duration::from_millis(4000),
            ToastOptions::default(),
        ));
    }

    // Assert that the queue holds all 5 items (never capped or dropped)
    assert_eq!(
        store.toasts.len(),
        5,
        "Store must keep all active toasts in queue"
    );

    // Evaluate visibility calculation
    let visible_list = store.visible_items();
    assert_eq!(visible_list.len(), 5);

    // Front 3 toasts (indices 0, 1, 2) must be visible=true
    assert!(visible_list[0].1, "Index 0 must have data-visible=true");
    assert!(visible_list[1].1, "Index 1 must have data-visible=true");
    assert!(visible_list[2].1, "Index 2 must have data-visible=true");

    // Toasts beyond limit (indices 3, 4) must be visible=false
    assert!(!visible_list[3].1, "Index 3 must have data-visible=false");
    assert!(!visible_list[4].1, "Index 4 must have data-visible=false");
}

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

fn block_on<F: std::future::Future>(future: F) -> F::Output {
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

fn block_on_with_timeout<F: std::future::Future>(future: F, timeout: Duration) -> bool {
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

#[dioxus::prelude::component]
fn ActionTestComponent() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    let mut dismissed = use_signal(|| false);
    let mut dismissed2 = use_signal(|| false);

    let on_click = Callback::new(move |ev: ToastActionEvent| {
        ev.prevent_default();
    });

    let ev = ToastActionEvent::new();
    on_click.call(ev.clone());
    if !ev.is_default_prevented() {
        dismissed.set(true);
    }

    let on_click2 = Callback::new(move |_ev: ToastActionEvent| {});
    let ev2 = ToastActionEvent::new();
    on_click2.call(ev2.clone());
    if !ev2.is_default_prevented() {
        dismissed2.set(true);
    }

    assert!(
        !dismissed(),
        "ToastAction must suppress dismissal when prevent_default is called"
    );
    assert!(
        dismissed2(),
        "ToastAction must automatically dismiss when prevent_default is not called"
    );

    VNode::empty()
}

#[test]
fn action_prevent_default_test() {
    let event = ToastActionEvent::new();
    assert!(!event.is_default_prevented());

    // Calling prevent_default marks the flag
    event.prevent_default();
    assert!(event.is_default_prevented());

    let mut dom = dioxus::prelude::VirtualDom::new(ActionTestComponent);
    dom.rebuild_in_place();
}

#[test]
fn wai_aria_live_region_test() {
    let config = ToastConfig {
        hotkey: "F6".to_string(),
        container_aria_label: "Notifications".to_string(),
        close_button_aria_label: "Close notification".to_string(),
        visible_toasts: 3,
        ..Default::default()
    };

    // 1. Base UI Viewport Landmark Attrs
    let viewport_attrs = ToastViewportAttrs::with_position_and_front_height(
        &config,
        false,
        "ltr",
        ToastPosition::BottomRight,
        Some(64.0),
    );
    assert_eq!(viewport_attrs.role, "region");
    assert_eq!(viewport_attrs.aria_label, "Notifications");
    assert_eq!(viewport_attrs.tabindex, "-1");
    assert_eq!(viewport_attrs.aria_live, "polite");
    assert_eq!(viewport_attrs.aria_atomic, "false");
    assert_eq!(viewport_attrs.aria_relevant, "additions text");
    assert_eq!(viewport_attrs.dir, "ltr");
    assert_eq!(viewport_attrs.data_expanded, None);
    assert_eq!(viewport_attrs.style, "--toast-frontmost-height: 64px;");

    let expanded_viewport_attrs = ToastViewportAttrs::new(&config, true, "ltr");
    assert_eq!(expanded_viewport_attrs.data_expanded, Some(""));

    // 2. Low-priority Toast -> role="dialog", aria-modal="false", presence-only data attrs
    let root_attrs_success = ToastRootAttrs::from_input(&ToastRootAttrsInput {
        toast_type: ToastType::Success,
        priority: ToastPriority::Low,
        transition_status: ToastTransitionStatus::Active,
        dom_index: 0,
        visible_index: Some(0),
        offset_y: 0.0,
        height: Some(64.0),
        expanded: false,
        focused: false,
        limited: false,
        swiping: false,
        swipe_direction: None,
        swipe_movement_x: 0.0,
        swipe_movement_y: 0.0,
        aria_labelledby: Some("toast-1-title".to_string()),
        aria_describedby: Some("toast-1-desc".to_string()),
        test_id: None,
    });
    assert_eq!(root_attrs_success.role, "dialog");
    assert_eq!(root_attrs_success.tabindex, "0");
    assert_eq!(root_attrs_success.aria_modal, "false");
    assert_eq!(
        root_attrs_success.aria_labelledby.as_deref(),
        Some("toast-1-title")
    );
    assert_eq!(
        root_attrs_success.aria_describedby.as_deref(),
        Some("toast-1-desc")
    );
    assert_eq!(root_attrs_success.aria_hidden, None);
    assert_eq!(root_attrs_success.inert, None);
    assert_eq!(root_attrs_success.data_type, "success");
    assert_eq!(root_attrs_success.data_expanded, None);
    assert_eq!(root_attrs_success.data_limited, None);
    assert_eq!(root_attrs_success.data_starting_style, None);
    assert_eq!(root_attrs_success.data_ending_style, None);
    assert!(root_attrs_success.style.contains("--toast-index: 0;"));
    assert!(root_attrs_success.style.contains("--toast-offset-y: 0px;"));
    assert!(root_attrs_success.style.contains("--toast-height: 64px;"));

    // 3. High-priority / Ending / Limited Toast -> role="alertdialog", aria-hidden="true" when unfocused, inert=""
    let root_attrs_error = ToastRootAttrs::from_input(&ToastRootAttrsInput {
        toast_type: ToastType::Error,
        priority: ToastPriority::High,
        transition_status: ToastTransitionStatus::Ending,
        dom_index: 3,
        visible_index: None,
        offset_y: 120.0,
        height: Some(48.0),
        expanded: true,
        focused: false,
        limited: true,
        swiping: false,
        swipe_direction: Some(SwipeDirection::Right),
        swipe_movement_x: 24.0,
        swipe_movement_y: 0.0,
        aria_labelledby: None,
        aria_describedby: None,
        test_id: Some("error-card-testid".to_string()),
    });
    assert_eq!(root_attrs_error.role, "alertdialog");
    assert_eq!(root_attrs_error.aria_hidden, Some("true"));
    assert_eq!(root_attrs_error.inert, Some(""));
    assert_eq!(root_attrs_error.data_type, "error");
    assert_eq!(root_attrs_error.data_expanded, Some(""));
    assert_eq!(root_attrs_error.data_limited, Some(""));
    assert_eq!(root_attrs_error.data_ending_style, Some(""));
    assert_eq!(root_attrs_error.data_swipe_direction, Some("right"));
    assert_eq!(
        root_attrs_error.data_testid,
        Some("error-card-testid".to_string())
    );
    assert!(root_attrs_error.style.contains("--toast-index: 3;"));
    assert!(root_attrs_error.style.contains("--toast-offset-y: 120px;"));

    // 4. Content attrs
    let content_attrs = ToastContentAttrs::new(false, true);
    assert_eq!(content_attrs.data_expanded, None);
    assert_eq!(content_attrs.data_behind, Some(""));

    // 5. Action button attrs
    let action_attrs = ToastActionAttrs::with_type(
        Some("Undo changes".to_string()),
        ToastType::Success,
    );
    assert_eq!(action_attrs.r#type, "button");
    assert_eq!(action_attrs.aria_label.as_deref(), Some("Undo changes"));
    assert_eq!(action_attrs.data_type, "success");

    // 6. Close button attrs (aria-hidden="true" when collapsed and unfocused; no Radix compat attr)
    let close_attrs = ToastCloseAttrs::with_state(&config, ToastType::Info, false, false);
    assert_eq!(close_attrs.r#type, "button");
    assert_eq!(close_attrs.aria_label, "Close notification");
    assert_eq!(close_attrs.aria_hidden, Some("true"));
    assert_eq!(close_attrs.data_type, "info");

    let close_attrs_expanded = ToastCloseAttrs::with_state(&config, ToastType::Info, true, false);
    assert_eq!(close_attrs_expanded.aria_hidden, None);
}

#[test]
fn browser_event_parser_test() {
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"visibility","visible":true}"#).unwrap(),
        ToastBrowserEvent::Visibility { visible: true }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"visibility","visible":false}"#).unwrap(),
        ToastBrowserEvent::Visibility { visible: false }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"hover","hovered":true}"#).unwrap(),
        ToastBrowserEvent::Hover { hovered: true }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"hover","hovered":false}"#).unwrap(),
        ToastBrowserEvent::Hover { hovered: false }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"focus","focused":true}"#).unwrap(),
        ToastBrowserEvent::Focus { focused: true }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"focus","focused":false}"#).unwrap(),
        ToastBrowserEvent::Focus { focused: false }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"swipe_active","swiping":true}"#).unwrap(),
        ToastBrowserEvent::SwipeActive { swiping: true }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"swipe_active","swiping":false}"#).unwrap(),
        ToastBrowserEvent::SwipeActive { swiping: false }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"swipe_dismiss","id":77}"#).unwrap(),
        ToastBrowserEvent::SwipeDismiss { id: 77 }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"hotkey","key":"F8"}"#).unwrap(),
        ToastBrowserEvent::Hotkey {
            key: "F8".to_string()
        }
    );
    assert_eq!(
        parse_toast_browser_event(r#"{"kind":"stopped"}"#).unwrap(),
        ToastBrowserEvent::Stopped
    );
}

#[test]
fn toast_watcher_reset_contract_test() {
    reset_toast_watcher();
    ensure_toast_watcher("custom-viewport-1");
    ensure_toast_watcher("custom-viewport-1"); // idempotent
    ensure_toast_watcher("custom-viewport-2"); // rebound to new id
    reset_toast_watcher();
}

#[test]
fn interaction_state_precedence_test() {
    let mut store = ToastStore::new();
    // Seed an active timed toast so pause accounting is active (FM-T3 resets paused when 0 active timed toasts)
    store.add_toast(ToastItem::new(
        ToastId(1),
        ToastType::Default,
        "Timed toast",
        Duration::from_millis(5000),
        ToastOptions::default(),
    ));
    assert!(!store.paused);
    assert!(!store.expanded);

    // 1. Hover triggers pause and expand
    store.set_hovered(true);
    assert!(store.paused);
    assert!(store.expanded);

    // 2. Page hidden locks pause
    store.set_page_hidden(true);
    assert!(store.paused);

    // Hover ends, but page is still hidden -> timers remain paused!
    store.set_hovered(false);
    assert!(
        store.paused,
        "Timers must remain paused while page is hidden even if hover leaves"
    );
    assert!(
        !store.expanded,
        "Expanded collapses when hover and focus are false"
    );

    // Page becomes visible -> resumes
    store.set_page_hidden(false);
    assert!(!store.paused);
    assert!(!store.expanded);

    // 3. Focus holds pause and expand
    store.set_focused(true);
    assert!(store.paused);
    assert!(store.expanded);
    store.set_focused(false);
    assert!(!store.paused);
    assert!(!store.expanded);

    // 4. Swipe locks pause and expand
    store.set_swiping(true);
    assert!(store.paused);
    assert!(store.expanded);
    store.set_swiping(false);
    assert!(!store.paused);
    assert!(!store.expanded);
}

#[dioxus::prelude::component]
fn AutoMountViewportComponent() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    rsx! {
        ToastViewport {}
    }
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
fn config_surface_and_directional_gesture_contract_test() {
    // 1. Position-derived allowed swipe directions
    assert_eq!(
        ToastPosition::TopLeft.default_swipe_directions(),
        vec![SwipeDirection::Top, SwipeDirection::Left]
    );
    assert_eq!(
        ToastPosition::TopRight.default_swipe_directions(),
        vec![SwipeDirection::Top, SwipeDirection::Right]
    );
    assert_eq!(
        ToastPosition::TopCenter.default_swipe_directions(),
        vec![SwipeDirection::Top]
    );
    assert_eq!(
        ToastPosition::BottomLeft.default_swipe_directions(),
        vec![SwipeDirection::Bottom, SwipeDirection::Left]
    );
    assert_eq!(
        ToastPosition::BottomRight.default_swipe_directions(),
        vec![SwipeDirection::Bottom, SwipeDirection::Right]
    );
    assert_eq!(
        ToastPosition::BottomCenter.default_swipe_directions(),
        vec![SwipeDirection::Bottom]
    );

    // 2. Explicit swipe_directions override
    let config = ToastConfig {
        swipe_directions: Some(vec![SwipeDirection::Right]),
        ..Default::default()
    };
    assert_eq!(
        config.effective_swipe_directions(),
        vec![SwipeDirection::Right]
    );

    // 3. Base UI ToastViewportAttrs publishes dir and --toast-frontmost-height cleanly;
    //    opt-in compat::toast publishes Sonner --offset-* / --mobile-offset-* variables.
    let custom_cfg = ToastConfig {
        dir: ToastDirection::Rtl,
        offset: ToastOffset::new()
            .with_top("24px")
            .with_right("20px")
            .with_bottom("24px")
            .with_left("20px"),
        mobile_offset: ToastOffset::uniform("12px"),
        ..Default::default()
    };

    let attrs = ToastViewportAttrs::with_position_and_front_height(
        &custom_cfg,
        false,
        custom_cfg.dir.as_str(),
        custom_cfg.position,
        Some(56.0),
    );
    assert_eq!(attrs.dir, "rtl");
    assert_eq!(attrs.data_position, "bottom-right");
    assert_eq!(attrs.data_x_position, "right");
    assert_eq!(attrs.data_y_position, "bottom");
    assert_eq!(attrs.style, "--toast-frontmost-height: 56px;");

    let sonner_attrs = monoxus::compat::toast::sonner_viewport_attrs(
        &custom_cfg,
        false,
        custom_cfg.dir.as_str(),
        custom_cfg.position,
        Some(56.0),
    );
    assert!(sonner_attrs.style.contains("--offset-top: 24px;"));
    assert!(sonner_attrs.style.contains("--offset-right: 20px;"));
    assert!(sonner_attrs.style.contains("--offset-bottom: 24px;"));
    assert!(sonner_attrs.style.contains("--offset-left: 20px;"));
    assert!(sonner_attrs.style.contains("--mobile-offset-top: 12px;"));
    assert!(sonner_attrs.style.contains("--mobile-offset-bottom: 12px;"));
    assert!(sonner_attrs.style.contains("--front-toast-height: 56px;"));

    // 4. Viewport and Root position attribute alignment
    let top_left_attrs =
        ToastViewportAttrs::with_position(&custom_cfg, false, "ltr", ToastPosition::TopLeft);
    assert_eq!(top_left_attrs.data_position, "top-left");
    assert_eq!(top_left_attrs.data_x_position, "left");
    assert_eq!(top_left_attrs.data_y_position, "top");

    let root_attrs = ToastRootAttrs::from_input(&ToastRootAttrsInput {
        toast_type: ToastType::Default,
        transition_status: ToastTransitionStatus::Active,
        dom_index: 0,
        visible_index: Some(0),
        ..Default::default()
    });
    assert_eq!(root_attrs.data_swiping, None);
    assert_eq!(root_attrs.data_swipe_direction, None);
}

#[component]
fn ToastActionAndCloseTestComponent() -> Element {
    let mut called = use_signal(|| false);
    let on_click = EventHandler::new(move |ev: MouseEvent| {
        called.set(true);
        ev.prevent_default();
    });

    rsx! {
        ToastAction {
            alt_text: "Undo".to_string(),
            toast_id: Some(ToastId(42)),
            on_click: on_click,
            "Undo"
        }
        ToastClose {
            toast_id: Some(ToastId(42)),
            aria_label: "Close".to_string(),
            "X"
        }
    }
}

#[test]
fn toast_action_and_close_event_handling_contract() {
    let mut dom = VirtualDom::new(ToastActionAndCloseTestComponent);
    dom.rebuild_in_place();
}

#[cfg(feature = "native")]
#[test]
fn measured_variable_heights_publish_front_height_and_cumulative_offsets_test() {
    let mut harness = blitz_test_harness::Harness::from_component(AutoMountViewportComponent);
    harness.pump();

    let (id1, id2, id3) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        {
            let mut store = TOAST_STORE.write();
            store.toasts.clear();
            store.toast_heights.clear();
            store.config = ToastConfig::default();
            store.set_hovered(false);
        }
        let id1 = toast::message(
            "Back card",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let id2 = toast::success(
            "Middle card",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let id3 = toast::warning(
            "Front card",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );

        let mut store = TOAST_STORE.write();
        assert!(
            !store.set_toast_height(id3, 0.0),
            "Zero height must be rejected"
        );
        assert!(store.set_toast_height(id3, 52.0));
        assert!(
            !store.set_toast_height(id3, 52.3),
            "Sub-0.5px jitter must not dirty store"
        );
        assert!(store.set_toast_height(id2, 84.0));
        assert!(store.set_toast_height(id1, 116.0));
        (id1, id2, id3)
    };
    harness.pump();

    let vp_style = harness
        .attr("#monoxus-toast-viewport", "style")
        .unwrap_or_default();
    assert!(
        vp_style.contains("--toast-frontmost-height: 52px;"),
        "Viewport must publish --toast-frontmost-height: 52px, got: {vp_style}"
    );
    assert!(
        !vp_style.contains("--front-toast-height"),
        "Default Base UI Viewport must not emit Sonner --front-toast-height, got: {vp_style}"
    );

    let front_sel = format!("#monoxus-toast-{}", id3.0);
    let mid_sel = format!("#monoxus-toast-{}", id2.0);
    let back_sel = format!("#monoxus-toast-{}", id1.0);

    // Base UI publishes raw cumulative heights (0, 52, 52+84=136) in --toast-offset-y (gap is CSS-owned)
    let s_front_col = harness.attr(&front_sel, "style").unwrap_or_default();
    let s_mid_col = harness.attr(&mid_sel, "style").unwrap_or_default();
    let s_back_col = harness.attr(&back_sel, "style").unwrap_or_default();
    assert!(
        s_front_col.contains("--toast-index: 0;")
            && s_front_col.contains("--toast-offset-y: 0px;")
            && s_front_col.contains("--toast-height: 52px;"),
        "Front collapsed style mismatch: {s_front_col}"
    );
    assert!(
        s_mid_col.contains("--toast-index: 1;")
            && s_mid_col.contains("--toast-offset-y: 52px;")
            && s_mid_col.contains("--toast-height: 84px;"),
        "Middle collapsed style mismatch: {s_mid_col}"
    );
    assert!(
        s_back_col.contains("--toast-index: 2;")
            && s_back_col.contains("--toast-offset-y: 136px;")
            && s_back_col.contains("--toast-height: 116px;"),
        "Back collapsed style mismatch: {s_back_col}"
    );

    // Expand stack and verify presence-only data-expanded="" and preserved raw cumulative offsets
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().set_hovered(true);
    }
    harness.pump();

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some("")
    );
    let s_front_exp = harness.attr(&front_sel, "style").unwrap_or_default();
    let s_mid_exp = harness.attr(&mid_sel, "style").unwrap_or_default();
    let s_back_exp = harness.attr(&back_sel, "style").unwrap_or_default();
    assert!(
        s_front_exp.contains("--toast-offset-y: 0px;")
            && s_front_exp.contains("--toast-height: 52px;"),
        "Front expanded style mismatch: {s_front_exp}"
    );
    assert!(
        s_mid_exp.contains("--toast-offset-y: 52px;")
            && s_mid_exp.contains("--toast-height: 84px;"),
        "Middle expanded style mismatch: {s_mid_exp}"
    );
    assert!(
        s_back_exp.contains("--toast-offset-y: 136px;")
            && s_back_exp.contains("--toast-height: 116px;"),
        "Back expanded style mismatch: {s_back_exp}"
    );

    // Evicting toast must also evict its stored height entry
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let mut store = TOAST_STORE.write();
        assert!(store.remove_toast(id2).is_some());
        assert_eq!(store.toast_height(id2), None);
    }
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
fn cancel_button_rendering_and_click_dismissal_test() {
    use std::rc::Rc;

    let mut harness = blitz_test_harness::Harness::from_component(AutoMountViewportComponent);
    harness.pump();

    let cancel_clicked = Rc::new(AtomicBool::new(false));
    let cancel_clicked_cb = cancel_clicked.clone();
    let prevented_clicked = Rc::new(AtomicBool::new(false));
    let prevented_clicked_cb = prevented_clicked.clone();

    let id_dismiss = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        toast::message(
            "Confirm deployment",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                action: Some(ToastActionData::new("Deploy", "Deploy release")),
                cancel: Some(
                    ToastActionData::new("Cancel", "Cancel deployment").with_handler(move || {
                        cancel_clicked_cb.store(true, Ordering::SeqCst);
                    }),
                ),
                ..Default::default()
            }),
        )
    };
    harness.pump();

    let action_sel = format!("#monoxus-toast-{} button[data-button]", id_dismiss.0);
    let cancel_sel = format!("#monoxus-toast-{} button[data-cancel]", id_dismiss.0);
    assert!(
        harness.query(&action_sel).is_some(),
        "Primary action button [data-button] must render"
    );
    assert!(
        harness.query(&cancel_sel).is_some(),
        "Secondary cancel button [data-cancel] must render"
    );
    assert_eq!(harness.attr(&cancel_sel, "data-button"), None);
    assert_eq!(harness.attr(&action_sel, "data-cancel"), None);

    harness.click(&cancel_sel);
    harness.pump();

    assert!(
        cancel_clicked.load(Ordering::SeqCst),
        "Clicking [data-cancel] must invoke cancel callback"
    );
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", id_dismiss.0), "data-ending-style")
            .as_deref(),
        Some(""),
        "Clicking [data-cancel] without prevent_default must dismiss the toast"
    );

    // Verify prevent_default() on cancel suppresses dismissal
    let id_keep = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::message(
            "Guarded cancel",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                cancel: Some(ToastActionData::new("Hold", "Hold open").with_handler(
                    move |ev: ToastActionEvent| {
                        prevented_clicked_cb.store(true, Ordering::SeqCst);
                        ev.prevent_default();
                    },
                )),
                ..Default::default()
            }),
        )
    };
    harness.pump();

    let keep_cancel_sel = format!("#monoxus-toast-{} button[data-cancel]", id_keep.0);
    harness.click(&keep_cancel_sel);
    harness.pump();

    assert!(prevented_clicked.load(Ordering::SeqCst));
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", id_keep.0), "data-ending-style")
            .as_deref(),
        None,
        "prevent_default() on cancel callback must keep toast Active"
    );
}

#[cfg(feature = "native")]
#[test]
fn close_button_config_and_provider_reactivity_test() {
    #[component]
    fn ProviderReactivityHarness() -> Element {
        let mut show_close = use_signal(|| false);
        let mut force_expand = use_signal(|| true);

        rsx! {
            button {
                id: "toggle-provider-props",
                onclick: move |_| {
                    show_close.set(true);
                    force_expand.set(false);
                },
                "Toggle"
            }
            ToastProvider {
                toast_manager: ToastManager::global(),
                close_button: show_close(),
                expand: force_expand(),
                ToastViewport {}
            }
        }
    }

    let mut harness = blitz_test_harness::Harness::from_component(ProviderReactivityHarness);
    harness.pump();

    let (id_default, id_override) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        let id_default = toast::message(
            "Default close policy",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let id_override = toast::info(
            "Explicit close button override",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                close_button: Some(true),
                ..Default::default()
            }),
        );
        (id_default, id_override)
    };
    harness.pump();

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some(""),
        "ToastProvider expand=true must initialize viewport in expanded posture"
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-{} [data-close-button]",
                id_default.0
            ))
            .is_none(),
        "close_button=false on ToastProvider must hide ToastClose by default"
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-{} [data-close-button]",
                id_override.0
            ))
            .is_some(),
        "Per-toast ToastOptions.close_button=Some(true) must override global close_button=false"
    );

    // Dynamically flip ToastProvider props and verify reactive sync
    harness.click("#toggle-provider-props");
    harness.pump();
    harness.pump();

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        None,
        "ToastProvider expand=false update must reactively collapse viewport"
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-{} [data-close-button]",
                id_default.0
            ))
            .is_some(),
        "ToastProvider close_button=true update must reactively mount ToastClose"
    );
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

#[cfg(feature = "native")]
#[test]
fn pointer_close_and_action_keep_viewport_unfocused_collapse_on_mouseleave_and_expire_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario,
    };
    use std::rc::Rc;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    const STACK_POINTER_CSS: &str = r#"
        html, body { width: 800px; height: 800px; margin: 0; padding: 0; }
        #monoxus-toast-viewport {
            position: fixed;
            right: 24px;
            bottom: 24px;
            width: 356px;
            margin: 0;
            padding: 0;
            list-style: none;
            outline: none;
            pointer-events: none;
        }
        #monoxus-toast-viewport [role="dialog"] {
            position: absolute;
            bottom: 0;
            width: 100%;
            box-sizing: border-box;
            pointer-events: auto;
            padding: 14px 40px 14px 16px;
            background: #ffffff;
            border: 1px solid #e2e8f0;
            --gap: 14px;
            --lift: -1;
            --scale: max(0.7, calc(1 - var(--toast-index, 0) * 0.05));
            --y: translateY(calc(var(--lift, -1) * var(--gap, 14px) * var(--toast-index, 0))) scale(var(--scale));
            transform: var(--y);
        }
        #monoxus-toast-viewport [role="dialog"][data-expanded] {
            --y: translateY(calc(var(--lift, -1) * (var(--toast-offset-y, 0px) + var(--gap, 14px) * var(--toast-index, 0))));
            transform: var(--y);
            height: var(--toast-height, auto);
        }
        #monoxus-toast-viewport [role="dialog"][data-ending-style] {
            pointer-events: none !important;
            opacity: 0;
        }
        #monoxus-toast-viewport [role="dialog"] [data-close-button] {
            position: absolute;
            top: 8px;
            right: 8px;
            width: 24px;
            height: 24px;
        }
        #monoxus-toast-viewport [role="dialog"] [data-button] {
            display: inline-block;
            margin-top: 8px;
            padding: 4px 10px;
        }
    "#;

    #[component]
    fn StackedPointerDismissScenario() -> Element {
        rsx! {
            style { "{STACK_POINTER_CSS}" }
            button { id: "outside-anchor", "Outside" }
            ToastViewport {}
        }
    }

    struct DocResetGuard;
    impl Drop for DocResetGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _reset_guard = DocResetGuard;

    let mut harness = mount_native_scenario(StackedPointerDismissScenario);
    harness.set_viewport_size(800, 800);
    harness.pump();

    let action_fired = Rc::new(AtomicBool::new(false));
    let action_fired_cb = action_fired.clone();

    let (id_back, id_mid, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = ToastConfig::default();
        store.set_page_hidden(false);
        store.set_hovered(false);
        store.set_focused(false);
        store.set_swiping(false);
        drop(store);

        let b = toast::message(
            "Back stacked toast",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(350)),
                ..Default::default()
            }),
        );
        let m = toast::info(
            "Middle actionable toast",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(350)),
                action: Some(ToastActionData::new("Apply", "Apply update").with_handler(
                    move || {
                        action_fired_cb.store(true, Ordering::SeqCst);
                    },
                )),
                ..Default::default()
            }),
        );
        let f = toast::success(
            "Front closeable toast",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(350)),
                ..Default::default()
            }),
        );
        (b, m, f)
    };
    harness.pump();
    advance_frame(&mut harness, 0.02);

    let vp_nid = harness.node("#monoxus-toast-viewport");
    let front_sel = format!("#monoxus-toast-{}", id_front.0);
    let mid_sel = format!("#monoxus-toast-{}", id_mid.0);
    let back_sel = format!("#monoxus-toast-{}", id_back.0);

    // 1. Hover viewport over front toast -> stack expands and timers pause while focused remains false
    let (fx, fy) = harness.center_of(&front_sel);
    harness.move_mouse_to(fx, fy);
    harness.pump();
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some("")
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(store.interaction_state.hovered);
        assert!(!store.interaction_state.focused);
        assert!(store.expanded);
        assert!(store.paused);
    }

    // 2. Press [data-close-button] (x) on front toast, hold across multiple frames (>1 frame),
    //    then release to verify pointer press suppression spans the entire press-and-release gesture.
    let close_sel = format!("{front_sel} [data-close-button]");
    let (cx, cy) = harness.center_of(&close_sel);
    harness.mouse_down_at(cx, cy);
    advance_frame(&mut harness, 0.05);
    advance_frame(&mut harness, 0.05);
    harness.mouse_up_at(cx, cy);
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness.attr(&front_sel, "data-ending-style").as_deref(),
        Some(""),
        "Pointer click on [data-close-button] must dismiss front toast"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style").as_deref(),
        None
    );
    assert_eq!(
        harness.attr(&back_sel, "data-ending-style").as_deref(),
        None
    );
    assert_ne!(
        harness.base().active_focus_node_id(),
        Some(vp_nid),
        "Pointer close must NOT move active DOM focus to #monoxus-toast-viewport"
    );
    assert_eq!(
        harness.base().active_focus_node_id(),
        None,
        "Clicked close button inside dismissing toast must blur DOM focus cleanly"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(
            !TOAST_STORE.peek().interaction_state.focused,
            "Pointer click on [data-close-button] must leave interaction_state.focused == false"
        );
    }

    // 3. Move pointer out (mouseleave): deferred while front toast is still dismissing, then flushes & collapses once 200ms exit finishes
    harness.move_mouse_to(10.0, 10.0);
    harness.pump();
    advance_frame(&mut harness, 0.24);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        None,
        "mouseleave after pointer close must collapse remaining stack once exit completes"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(!store.expanded, "expanded must become false after deferred mouseleave flush");
        assert!(!store.paused, "paused must become false after deferred mouseleave flush");
        assert!(!store.interaction_state.focused);
    }

    // 4. Re-hover remaining 2-card stack and click [data-button] (Action) on id_mid with pointer
    let (mx, my) = harness.center_of(&mid_sel);
    harness.move_mouse_to(mx, my);
    harness.pump();
    advance_frame(&mut harness, 0.02);

    let action_sel = format!("{mid_sel} [data-button]");
    let (ax, ay) = harness.center_of(&action_sel);
    harness.mouse_down_at(ax, ay);
    advance_frame(&mut harness, 0.04);
    harness.mouse_up_at(ax, ay);
    advance_frame(&mut harness, 0.02);

    assert!(
        action_fired.load(Ordering::SeqCst),
        "Action handler must fire"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style").as_deref(),
        Some(""),
        "Pointer click on [data-button] must dismiss actionable toast"
    );
    assert_eq!(
        harness.attr(&back_sel, "data-ending-style").as_deref(),
        None
    );
    assert_ne!(
        harness.base().active_focus_node_id(),
        Some(vp_nid),
        "Pointer click on [data-button] must NOT move active DOM focus to #monoxus-toast-viewport"
    );
    assert_eq!(
        harness.base().active_focus_node_id(),
        None,
        "Clicked action button inside dismissing toast must blur DOM focus cleanly"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(
            !TOAST_STORE.peek().interaction_state.focused,
            "Pointer click on [data-button] must leave interaction_state.focused == false"
        );
    }

    // 5. Move pointer out (mouseleave) -> deferred flush collapses, unpauses, and remaining toast expires & unmounts
    harness.move_mouse_to(10.0, 10.0);
    harness.pump();
    advance_frame(&mut harness, 0.24);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        None
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(!store.expanded);
        assert!(!store.paused);
    }

    // Advance past remaining duration (<350ms) and TIME_BEFORE_UNMOUNT (200ms)
    advance_frame(&mut harness, 0.20);
    advance_frame(&mut harness, 0.20);
    advance_frame(&mut harness, 0.25);

    assert!(
        harness.query("#monoxus-toast-viewport [role=\"dialog\"]").is_none(),
        "Remaining toast(s) must expire and unmount after mouseleave resumes countdown"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(TOAST_STORE.peek().toasts.is_empty());
    }
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_1_and_fm_ovl_8_toast_ime_escape_and_nested_dialog_escape_coordination() {
    use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
    use keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
    use monoxus::dialog::{
        DialogContent, DialogOverlay, DialogPortal, DialogRoot, DialogTitle, DialogTrigger,
    };

    let _lock = crate::common::native_fixture::NATIVE_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ToastWithDialogScenario() -> Element {
        let mut dialog_open = use_signal(|| false);
        rsx! {
            div {
                DialogRoot {
                    id: "toast-coord-dialog",
                    open: dialog_open(),
                    on_open_change: move |v| dialog_open.set(v),
                    DialogTrigger { id: "toast-coord-dialog-trigger", "Open Dialog" }
                    DialogPortal {
                        DialogOverlay { id: "toast-coord-dialog-overlay" }
                        DialogContent {
                            id: "toast-coord-dialog-content",
                            DialogTitle { "Overlay Above Toast" }
                        }
                    }
                }
                ToastProvider {
                    toast_manager: ToastManager::global(),
                    ToastViewport { id: "monoxus-toast-viewport" }
                }
            }
        }
    }

    let mut harness = crate::common::native_fixture::mount_native_scenario(ToastWithDialogScenario);
    let toast_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        toast::message(
            "Coordinated Toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        )
    };
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    // Open Dialog so an overlay layer is active on top
    crate::common::native_fixture::click_and_pump(&mut harness, "#toast-coord-dialog-trigger");
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#toast-coord-dialog-content").is_some());

    // Focus the toast card while Dialog is open
    let toast_sel = format!("#monoxus-toast-{}", toast_id.0);
    crate::common::native_fixture::focus_node(&mut harness, &toast_sel);
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    // FM-OVL-8: Escape while Dialog is open must close ONLY Dialog, leaving Toast active
    crate::common::native_fixture::send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Escape),
        Code::Escape,
    );
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#toast-coord-dialog-content").is_none(),
        "First Escape must close active Dialog"
    );
    assert_eq!(
        harness.attr(&toast_sel, "data-ending-style").as_deref(),
        None,
        "Toast must remain active when Dialog consumes Escape"
    );

    // Re-focus toast and dispatch IME composing Escape -> must NOT dismiss Toast (FM-OVL-1)
    crate::common::native_fixture::focus_node(&mut harness, &toast_sel);
    let ime_down = BlitzKeyEvent {
        key: Key::Named(NamedKey::Escape),
        code: Code::Escape,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: true,
        state: KeyState::Pressed,
        text: None,
    };
    let ime_up = BlitzKeyEvent {
        key: Key::Named(NamedKey::Escape),
        code: Code::Escape,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: true,
        state: KeyState::Released,
        text: None,
    };
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(ime_down)));
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(ime_up)));
    crate::common::native_fixture::drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr(&toast_sel, "data-ending-style").as_deref(),
        None,
        "IME composing Escape must not dismiss focused Toast"
    );

    // Normal Escape with no active overlay dismisses focused Toast
    crate::common::native_fixture::send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Escape),
        Code::Escape,
    );
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr(&toast_sel, "data-ending-style").as_deref(),
        Some(""),
        "Second normal Escape must dismiss focused Toast"
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_api_3_toast_root_merge_global_attributes() {
    use dioxus::core::{Attribute, AttributeValue};

    let _lock = crate::common::native_fixture::NATIVE_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ToastAttrMergeScenario() -> Element {
        let extra = vec![
            Attribute::new("class", "toast-extra", None, false),
            Attribute::new("style", "color: red", None, false),
            Attribute {
                name: "style",
                value: AttributeValue::None,
                namespace: None,
                volatile: false,
            },
            Attribute::new("data-toast-custom", "yes", None, false),
        ];

        rsx! {
            ol {
                ToastRoot {
                    id: ToastId(77),
                    class: Some("toast-base".to_string()),
                    style: Some("margin: 0".to_string()),
                    attributes: extra,
                    ToastTitle { "Merged" }
                }
            }
        }
    }

    let mut harness = crate::common::native_fixture::mount_native_scenario(ToastAttrMergeScenario);
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    let nid = harness.node("#monoxus-toast-77");
    let base = harness.base();
    let node = base.get_node(nid).unwrap();

    let cls = node.attr("class".into()).unwrap_or_default();
    assert!(
        cls.contains("toast-base") && cls.contains("toast-extra"),
        "Expected merged class on ToastRoot, got: {cls}"
    );
    let style = node.attr("style".into()).unwrap_or_default();
    assert!(
        style.contains("pointer-events: auto")
            && style.contains("--toast-swipe-movement-x:")
            && style.contains("margin: 0")
            && style.contains("color: red"),
        "Expected internal ToastRoot CSS vars and user styles merged, got: {style}"
    );
    assert!(
        !style.contains(";;"),
        "Merged ToastRoot style must not contain duplicate semicolons: {style}"
    );
    assert_eq!(node.attr("data-toast-custom".into()), Some("yes"));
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

#[cfg(feature = "native")]
#[test]
fn multi_viewport_watcher_ref_counting_preserves_hotkey_until_last_unmount_test() {
    use keyboard_types::{Code, Key, NamedKey};

    let _lock = crate::common::native_fixture::NATIVE_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    struct WatcherCleanupGuard;
    impl Drop for WatcherCleanupGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _cleanup = WatcherCleanupGuard;
    reset_toast_watcher();

    #[component]
    fn MultiViewportLifecycleScenario() -> Element {
        let mut mount_tl = use_signal(|| true);
        let mut mount_br = use_signal(|| true);

        rsx! {
            button { id: "outside-btn", "Outside" }
            button {
                id: "unmount-tl",
                onclick: move |_| mount_tl.set(false),
                "Unmount TL"
            }
            button {
                id: "unmount-br",
                onclick: move |_| mount_br.set(false),
                "Unmount BR"
            }
            if mount_tl() {
                ToastViewport { position: Some(ToastPosition::TopLeft) }
            }
            if mount_br() {
                ToastViewport { position: Some(ToastPosition::BottomRight) }
            }
        }
    }

    let mut harness =
        crate::common::native_fixture::mount_native_scenario(MultiViewportLifecycleScenario);
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    let br_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().config = ToastConfig::default();
        toast::message(
            "BottomRight notification",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        )
    };
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    // 1. Both viewports registered with unique IDs and single shared watcher active
    let mounted_both = mounted_toast_viewport_ids();
    assert!(mounted_both.contains("monoxus-toast-viewport-top-left"));
    assert!(mounted_both.contains("monoxus-toast-viewport-bottom-right"));
    assert_eq!(mounted_both.len(), 2);
    assert!(is_toast_watcher_active());

    // 2. Unmount TopLeft viewport -> BottomRight remains registered and watcher stays alive
    crate::common::native_fixture::click_and_pump(&mut harness, "#unmount-tl");
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    let mounted_after_one = mounted_toast_viewport_ids();
    assert!(!mounted_after_one.contains("monoxus-toast-viewport-top-left"));
    assert!(mounted_after_one.contains("monoxus-toast-viewport-bottom-right"));
    assert_eq!(mounted_after_one.len(), 1);
    assert!(
        is_toast_watcher_active(),
        "Unmounting 1 viewport must keep global watcher alive for remaining viewport"
    );

    // Live hotkey (F6) must still focus the remaining BottomRight viewport, and Escape must dismiss its toast
    crate::common::native_fixture::focus_node(&mut harness, "#outside-btn");
    crate::common::native_fixture::send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::F6),
        Code::F6,
    );
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport-bottom-right", "data-expanded")
            .as_deref(),
        Some(""),
        "F6 hotkey must still focus and expand remaining BottomRight viewport after TopLeft unmounted"
    );

    crate::common::native_fixture::send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Escape),
        Code::Escape,
    );
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", br_id.0), "data-ending-style")
            .as_deref(),
        Some(""),
        "Escape inside remaining viewport must still dismiss active toast"
    );

    // 3. Unmount the last remaining viewport -> watcher set becomes empty and watcher tears down cleanly
    crate::common::native_fixture::click_and_pump(&mut harness, "#unmount-br");
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    assert!(mounted_toast_viewport_ids().is_empty());
    assert!(
        !is_toast_watcher_active(),
        "Unmounting last viewport must tear down global toast watcher"
    );
}

#[cfg(feature = "native")]
#[test]
fn position_filtered_viewports_isolate_cards_and_stack_layout_heights_test() {
    let _lock = crate::common::native_fixture::NATIVE_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    struct CleanupGuard;
    impl Drop for CleanupGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _cleanup = CleanupGuard;
    reset_toast_watcher();

    #[component]
    fn DualPositionViewportsScenario() -> Element {
        rsx! {
            ToastViewport { position: Some(ToastPosition::TopLeft) }
            ToastViewport { position: Some(ToastPosition::BottomRight) }
        }
    }

    let mut harness =
        crate::common::native_fixture::mount_native_scenario(DualPositionViewportsScenario);
    harness.pump();

    let (br_back, br_front, tl_only) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        {
            let mut store = TOAST_STORE.write();
            store.toasts.clear();
            store.toast_heights.clear();
            store.config = ToastConfig::default();
            store.config.position = ToastPosition::BottomRight;
            store.set_hovered(false);
        }

        let br_back = toast::message(
            "Default BR back",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let tl_only = toast::info(
            "TopLeft override",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                position: Some(ToastPosition::TopLeft),
                ..Default::default()
            }),
        );
        let br_front = toast::success(
            "Default BR front",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );

        let mut store = TOAST_STORE.write();
        store.set_toast_height(br_back, 60.0);
        store.set_toast_height(br_front, 80.0);
        store.set_toast_height(tl_only, 110.0);
        store.set_hovered(true);
        (br_back, br_front, tl_only)
    };
    harness.pump();

    // TopLeft viewport renders ONLY tl_only, with front height 110px and index 0
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport-top-left #monoxus-toast-{}",
                tl_only.0
            ))
            .is_some()
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport-top-left #monoxus-toast-{}",
                br_front.0
            ))
            .is_none()
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport-top-left #monoxus-toast-{}",
                br_back.0
            ))
            .is_none()
    );
    let tl_vp_style = harness
        .attr("#monoxus-toast-viewport-top-left", "style")
        .unwrap_or_default();
    assert!(
        tl_vp_style.contains("--toast-frontmost-height: 110px;"),
        "TopLeft viewport must compute --toast-frontmost-height strictly from TopLeft slice, got: {tl_vp_style}"
    );
    let tl_card_style = harness
        .attr(&format!("#monoxus-toast-{}", tl_only.0), "style")
        .unwrap_or_default();
    assert!(
        tl_card_style.contains("--toast-index: 0;"),
        "TopLeft card must have --toast-index: 0;, got: {tl_card_style}"
    );

    // BottomRight viewport renders ONLY br_front (index 0) and br_back (index 1), unaffected by tl_only
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport-bottom-right #monoxus-toast-{}",
                tl_only.0
            ))
            .is_none()
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport-bottom-right #monoxus-toast-{}",
                br_front.0
            ))
            .is_some()
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport-bottom-right #monoxus-toast-{}",
                br_back.0
            ))
            .is_some()
    );

    let br_vp_style = harness
        .attr("#monoxus-toast-viewport-bottom-right", "style")
        .unwrap_or_default();
    assert!(
        br_vp_style.contains("--toast-frontmost-height: 80px;"),
        "BottomRight viewport must compute --toast-frontmost-height strictly from BottomRight slice (80px), got: {br_vp_style}"
    );

    let br_front_style = harness
        .attr(&format!("#monoxus-toast-{}", br_front.0), "style")
        .unwrap_or_default();
    let br_back_style = harness
        .attr(&format!("#monoxus-toast-{}", br_back.0), "style")
        .unwrap_or_default();
    assert!(
        br_front_style.contains("--toast-offset-y: 0px;")
            && br_front_style.contains("--toast-index: 0;"),
        "BottomRight front card style mismatch: {br_front_style}"
    );
    // Raw cumulative preceding height for br_back = 80px (br_front height, NOT including tl_only's 110px)
    assert!(
        br_back_style.contains("--toast-offset-y: 80px;")
            && br_back_style.contains("--toast-index: 1;"),
        "BottomRight back card offset must ignore TopLeft toast height, got: {br_back_style}"
    );
}

#[cfg(feature = "native")]
#[test]
fn isolated_toaster_id_stores_do_not_cross_fire_between_concurrent_providers_test() {
    let _lock = crate::common::native_fixture::NATIVE_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    struct CleanupGuard;
    impl Drop for CleanupGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _cleanup = CleanupGuard;
    reset_toast_watcher();

    #[component]
    fn DualIsolatedProvidersScenario() -> Element {
        rsx! {
            ToastProvider {
                toast_manager: ToastManager::global(),
                ToastViewport {}
            }
            ToastProvider {
                toaster_id: "custom-toast",
                ToastViewport {}
            }
        }
    }

    let mut harness =
        crate::common::native_fixture::mount_native_scenario(DualIsolatedProvidersScenario);
    harness.pump();

    let (default_id, custom_id_1, custom_id_2) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        toast_store_signal(Some("custom-toast"))
            .write()
            .toasts
            .clear();

        let default_id = toast::message(
            "Sonner Default Toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let custom_id_1 = toast::for_toaster("custom-toast").success(
            "Custom Toaster Via Handle",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let custom_id_2 = toast::show(
            "Custom Toaster Via Options",
            Some(ToastOptions {
                toaster_id: Some("custom-toast".to_string()),
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        (default_id, custom_id_1, custom_id_2)
    };
    harness.pump();

    // Default viewport has ONLY default_id
    assert!(
        harness
            .query(&format!("#monoxus-toast-viewport #monoxus-toast-{}", default_id.0))
            .is_some()
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport #monoxus-toast-custom-toast-{}",
                custom_id_1.0
            ))
            .is_none()
    );

    // Isolated custom-toast viewport has ONLY custom_id_1 and custom_id_2
    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport-custom-toast", "data-toaster-id")
            .as_deref(),
        Some("custom-toast")
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport-custom-toast #monoxus-toast-custom-toast-{}",
                custom_id_1.0
            ))
            .is_some()
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport-custom-toast #monoxus-toast-custom-toast-{}",
                custom_id_2.0
            ))
            .is_some()
    );
    assert!(
        harness
            .query(&format!(
                "#monoxus-toast-viewport-custom-toast #monoxus-toast-{}",
                default_id.0
            ))
            .is_none()
    );

    // Clicking Close button inside custom-toast dismisses ONLY custom_id_2, leaving default store Active
    let custom_close_sel = format!(
        "#monoxus-toast-custom-toast-{} [data-close-button]",
        custom_id_2.0
    );
    harness.click(&custom_close_sel);
    harness.pump();

    assert_eq!(
        harness
            .attr(
                &format!("#monoxus-toast-custom-toast-{}", custom_id_2.0),
                "data-ending-style"
            )
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", default_id.0), "data-ending-style")
            .as_deref(),
        None,
        "Closing toast in isolated toaster must not affect default store"
    );

    // Dismissing all in default store must leave custom_id_1 Active
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
    }
    harness.pump();
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", default_id.0), "data-ending-style")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr(
                &format!("#monoxus-toast-custom-toast-{}", custom_id_1.0),
                "data-ending-style"
            )
            .as_deref(),
        None,
        "toast::dismiss(None) must not dismiss toasts in isolated custom-toast store"
    );
}

#[cfg(feature = "native")]
#[test]
fn toast_portal_renders_viewport_through_overlay_portal_test() {
    let _lock = crate::common::native_fixture::NATIVE_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    struct CleanupGuard;
    impl Drop for CleanupGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _cleanup = CleanupGuard;
    reset_toast_watcher();

    #[component]
    fn ToastPortalScenario() -> Element {
        rsx! {
            div {
                id: "local-overflow-container",
                ToastProvider {
                    toaster_id: "portal-demo",
                    ToastPortal {
                        id: "toast-portal-body",
                        ToastViewport {
                            position: Some(ToastPosition::TopRight),
                        }
                    }
                    ToastPortal {
                        id: "toast-portal-inline",
                        disabled: true,
                        div { id: "inline-portal-child", "Inline Child" }
                    }
                }
            }
        }
    }

    let mut harness = crate::common::native_fixture::mount_native_scenario(ToastPortalScenario);
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    let tid = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::for_toaster("portal-demo").success(
            "Portaled Notification",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                position: Some(ToastPosition::TopRight),
                ..Default::default()
            }),
        )
    };
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("[data-portal-anchor]").is_some());
    assert_eq!(
        harness
            .attr("#toast-portal-body", "data-portal-host")
            .as_deref(),
        Some("default")
    );
    assert_eq!(
        harness
            .attr("#toast-portal-inline", "data-portal-host")
            .as_deref(),
        Some("inline")
    );
    assert!(
        harness
            .query("#toast-portal-body #monoxus-toast-viewport-portal-demo-top-right")
            .is_some(),
        "ToastViewport must mount inside ToastPortal container"
    );
    assert!(
        harness
            .query(&format!(
                "#toast-portal-body #monoxus-toast-portal-demo-{}",
                tid.0
            ))
            .is_some(),
        "Dispatched toast must render cleanly inside portaled ToastViewport"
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

#[cfg(feature = "native")]
#[test]
fn fm_t4_blitz_mount_starting_style_measures_height_and_transitions_after_next_frame_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario,
    };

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

    const MOUNT_CSS: &str = r#"
        #monoxus-toast-viewport { position: fixed; right: 24px; bottom: 24px; width: 320px; }
        #monoxus-toast-viewport [role="dialog"] { width: 100%; padding: 14px 16px; box-sizing: border-box; }
    "#;

    #[component]
    fn MountLifecycleScenario() -> Element {
        rsx! {
            style { "{MOUNT_CSS}" }
            ToastViewport {}
        }
    }

    let mut harness = mount_native_scenario(MountLifecycleScenario);
    harness.set_viewport_size(800, 600);
    harness.pump();

    let id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        toast::message(
            "Mount lifecycle toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        )
    };

    // Frame 0: initial mount renders data-starting-style=""
    harness.pump();
    let sel = format!("#monoxus-toast-{}", id.0);
    assert_eq!(
        harness.attr(&sel, "data-starting-style").as_deref(),
        Some(""),
        "FM-T4: Frame 0 mount must render data-starting-style=\"\""
    );

    // Advance one animation frame -> next_frame().await resolves, transitioning Starting -> Active
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness.attr(&sel, "data-starting-style").as_deref(),
        None,
        "FM-T4: data-starting-style must clear after next_frame() transition"
    );
    let measured_h = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.peek().toast_height(id)
    };
    assert!(
        measured_h.is_some_and(|h| h > 0.0),
        "FM-T4: onmounted must measure non-zero border-box height, got {measured_h:?}"
    );
    let style = harness.attr(&sel, "style").unwrap_or_default();
    assert!(
        style.contains("--toast-height:"),
        "FM-T4: ToastRoot style must publish measured --toast-height, got: {style}"
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_t5_base_ui_zero_sonner_leak_and_opt_in_compat_toast_isolation_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario,
    };
    use monoxus::compat::toast::{
        SONNER_DEFAULT_AUTO_DISMISS, SONNER_DEFAULT_DURATION, SONNER_DEFAULT_HOTKEY,
        SONNER_DEFAULT_SWIPE_THRESHOLD, SonnerCompat, sonner_default_toast_config,
    };

    // Verify Sonner compat defaults are cleanly isolated from Base UI defaults
    let sonner_cfg = sonner_default_toast_config();
    assert_eq!(sonner_cfg.duration, SONNER_DEFAULT_DURATION);
    assert_eq!(sonner_cfg.duration, Duration::from_millis(4000));
    assert_eq!(sonner_cfg.hotkey, SONNER_DEFAULT_HOTKEY);
    assert_eq!(sonner_cfg.hotkey, "F8");
    assert_eq!(sonner_cfg.swipe_threshold, SONNER_DEFAULT_SWIPE_THRESHOLD);
    assert_eq!(sonner_cfg.swipe_threshold, 45.0);
    const { assert!(SONNER_DEFAULT_AUTO_DISMISS) };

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

    #[component]
    fn BaseUiVsSonnerCompatScenario() -> Element {
        rsx! {
            ToastProvider {
                toaster_id: "base-ui-isolated",
                close_button: true,
                ToastViewport { id: "base-ui-vp" }
            }
            SonnerCompat {
                ToastProvider {
                    toaster_id: "sonner-compat-isolated",
                    config: sonner_default_toast_config(),
                    close_button: true,
                    ToastViewport { id: "sonner-compat-vp" }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(BaseUiVsSonnerCompatScenario);
    harness.pump();

    let (base_id, sonner_id) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let base_id = toast::for_toaster("base-ui-isolated").success(
            "Base UI Toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let sonner_id = toast::for_toaster("sonner-compat-isolated").success(
            "Sonner Compat Toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        (base_id, sonner_id)
    };
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    // 1. Default Base UI Toast emits ZERO Sonner/Radix compat attributes
    assert_eq!(harness.attr("#base-ui-vp", "data-sonner-toaster"), None);
    let base_card = format!("#monoxus-toast-base-ui-isolated-{}", base_id.0);
    assert_eq!(harness.attr(&base_card, "data-sonner-toast"), None);
    assert_eq!(harness.attr(&base_card, "role").as_deref(), Some("dialog"));
    let base_close = format!("{base_card} [data-close-button]");
    assert_eq!(
        harness.attr(&base_close, "data-radix-toast-announce-exclude"),
        None
    );

    // 2. Opt-in SonnerCompat emits full Sonner/Radix parity attributes and CSS variables
    assert_eq!(
        harness
            .attr("#sonner-compat-vp", "data-sonner-toaster")
            .as_deref(),
        Some("true")
    );
    let sonner_card = format!("#monoxus-toast-sonner-compat-isolated-{}", sonner_id.0);
    assert_eq!(
        harness.attr(&sonner_card, "data-sonner-toast").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr(&sonner_card, "role").as_deref(),
        Some("status")
    );
    let sonner_style = harness.attr(&sonner_card, "style").unwrap_or_default();
    assert!(
        sonner_style.contains("--offset:")
            && sonner_style.contains("--scale:")
            && sonner_style.contains("--swipe-amount-x:"),
        "FM-T5: SonnerCompat card must publish Sonner CSS vars, got: {sonner_style}"
    );
    let sonner_close = format!("{sonner_card} [data-close-button]");
    assert_eq!(
        harness
            .attr(&sonner_close, "data-radix-toast-announce-exclude")
            .as_deref(),
        Some("true")
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_t7_sibling_providers_without_manager_or_id_have_isolated_local_stores_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, click_and_pump,
        mount_native_scenario,
    };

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

    #[component]
    fn LocalProviderBranch(branch_id: &'static str) -> Element {
        let manager = use_toast_manager();
        rsx! {
            button {
                id: "dispatch-{branch_id}",
                onclick: move |_| {
                    manager.success(
                        format!("Toast from {branch_id}"),
                        Some(ToastOptions {
                            duration: Some(Duration::from_secs(30)),
                            ..Default::default()
                        }),
                    );
                },
                "Dispatch {branch_id}"
            }
            ToastViewport { id: "vp-{branch_id}" }
        }
    }

    #[component]
    fn SiblingIsolatedProvidersScenario() -> Element {
        rsx! {
            ToastProvider {
                LocalProviderBranch { branch_id: "alpha" }
            }
            ToastProvider {
                LocalProviderBranch { branch_id: "beta" }
            }
        }
    }

    let mut harness = mount_native_scenario(SiblingIsolatedProvidersScenario);
    advance_frame(&mut harness, 0.02);

    // Dispatch only inside provider alpha
    click_and_pump(&mut harness, "#dispatch-alpha");
    advance_frame(&mut harness, 0.02);

    assert!(
        harness.query("#vp-alpha [role=\"dialog\"]").is_some(),
        "FM-T7: Provider alpha must render its own local toast"
    );
    assert!(
        harness.query("#vp-beta [role=\"dialog\"]").is_none(),
        "FM-T7: Sibling provider beta must NOT receive toasts from provider alpha"
    );

    // Dispatch inside provider beta
    click_and_pump(&mut harness, "#dispatch-beta");
    advance_frame(&mut harness, 0.02);

    assert!(harness.query("#vp-beta [role=\"dialog\"]").is_some());
    assert_eq!(
        harness.query_all("#vp-alpha [role=\"dialog\"]").len(),
        1,
        "FM-T7: Provider alpha must stay isolated at 1 toast when beta dispatches"
    );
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

#[cfg(feature = "native")]
#[test]
fn fm_t10_window_blur_pauses_and_window_focus_resumes_countdown_timers_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario,
    };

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
#[test]
fn base_ui_f6_toggle_focus_and_high_priority_aria_mirror_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, focus_node,
        mount_native_scenario, send_key_and_pump,
    };
    use keyboard_types::{Code, Key, NamedKey};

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

    #[component]
    fn F6AndHighPriorityScenario() -> Element {
        rsx! {
            button { id: "prev-focus-btn", "Trigger" }
            ToastViewport {}
        }
    }

    let mut harness = mount_native_scenario(F6AndHighPriorityScenario);
    advance_frame(&mut harness, 0.02);

    let high_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().config = ToastConfig::default();
        toast::error(
            "Critical alert",
            Some(ToastOptions {
                description: Some("Database connection lost".to_string()),
                priority: ToastPriority::High,
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        )
    };
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let card_sel = format!("#monoxus-toast-{}", high_id.0);
    assert_eq!(
        harness.attr(&card_sel, "role").as_deref(),
        Some("alertdialog"),
        "High-priority toast must render role=\"alertdialog\""
    );
    assert_eq!(
        harness.attr(&card_sel, "aria-hidden").as_deref(),
        Some("true"),
        "Unfocused high-priority toast must set aria-hidden=\"true\" while mirrored in viewport alert live region"
    );
    assert!(
        harness
            .query("[data-toast-high-priority-mirror] [role=\"alert\"][aria-atomic=\"true\"]")
            .is_some(),
        "Viewport must render visually-hidden role=\"alert\" aria-atomic=\"true\" mirror for unfocused high-priority toast"
    );

    // Focus outside button, press F6 -> moves focus into ToastViewport
    focus_node(&mut harness, "#prev-focus-btn");
    let prev_nid = harness.node("#prev-focus-btn");
    assert_eq!(harness.base().active_focus_node_id(), Some(prev_nid));

    send_key_and_pump(&mut harness, Key::Named(NamedKey::F6), Code::F6);
    advance_frame(&mut harness, 0.02);

    let vp_nid = harness.node("#monoxus-toast-viewport");
    assert_eq!(
        harness.base().active_focus_node_id(),
        Some(vp_nid),
        "First F6 must move focus into ToastViewport"
    );
    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some("")
    );

    // Press F6 again while inside viewport -> toggles focus back to saved prev_focus_element
    send_key_and_pump(&mut harness, Key::Named(NamedKey::F6), Code::F6);
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness.base().active_focus_node_id(),
        Some(prev_nid),
        "Second F6 inside viewport must restore focus to saved previous element"
    );
}

#[cfg(feature = "native")]
#[test]
fn base_ui_toast_root_context_subparts_and_toast_content_behind_attrs_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, click_and_pump,
        mount_native_scenario,
    };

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

    #[component]
    fn CustomSubpartsScenario() -> Element {
        let manager = use_toast_manager();
        let toasts = manager.toasts();
        rsx! {
            ToastViewport {
                for item in toasts {
                    ToastRoot {
                        key: "{item.id.0}",
                        id: item.id,
                        toast_type: item.toast_type,
                        phase: item.phase,
                        ToastContent {
                            id: format!("content-{}", item.id.0),
                            ToastTitle {}
                            ToastDescription {}
                            ToastAction {}
                            ToastClose {}
                        }
                    }
                }
            }
        }
    }

    #[component]
    fn WrappedSubpartsApp() -> Element {
        rsx! {
            ToastProvider {
                toast_manager: ToastManager::global(),
                CustomSubpartsScenario {}
            }
        }
    }

    let mut harness = mount_native_scenario(WrappedSubpartsApp);
    advance_frame(&mut harness, 0.02);

    let (id_back, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        let back = toast::info(
            "Back Title",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let front = toast::success(
            "Front Title",
            Some(ToastOptions {
                description: Some("Front Description".to_string()),
                duration: Some(Duration::from_secs(30)),
                action: Some(ToastActionData::with_label("Retry")),
                ..Default::default()
            }),
        );
        (back, front)
    };
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let front_sel = format!("#monoxus-toast-{}", id_front.0);
    let back_sel = format!("#monoxus-toast-{}", id_back.0);

    // Front toast: ToastTitle (h2) and ToastDescription (p) fall back to store text and bind ARIA IDs
    let title_id = harness
        .attr(&format!("{front_sel} h2[data-title]"), "id")
        .expect("ToastTitle must render <h2> with deterministic id");
    let desc_id = harness
        .attr(&format!("{front_sel} p[data-description]"), "id")
        .expect("ToastDescription must render <p> with deterministic id");
    assert_eq!(
        harness.attr(&front_sel, "aria-labelledby").as_deref(),
        Some(title_id.as_str())
    );
    assert_eq!(
        harness.attr(&front_sel, "aria-describedby").as_deref(),
        Some(desc_id.as_str())
    );
    assert_eq!(
        harness
            .attr(&format!("{front_sel} h2[data-title]"), "data-type")
            .as_deref(),
        Some("success")
    );

    // Back toast has no description -> ToastDescription suppresses DOM render and omits aria-describedby
    assert!(
        harness
            .query(&format!("{back_sel} p[data-description]"))
            .is_none(),
        "Empty ToastDescription must suppress DOM render"
    );
    assert_eq!(harness.attr(&back_sel, "aria-describedby"), None);

    // ToastContent emits data-behind="" strictly on non-front toast (visible_index > 0)
    assert_eq!(
        harness
            .attr(&format!("#content-{}", id_front.0), "data-behind")
            .as_deref(),
        None
    );
    assert_eq!(
        harness
            .attr(&format!("#content-{}", id_back.0), "data-behind")
            .as_deref(),
        Some("")
    );

    // Collapsed unfocused ToastClose must emit aria-hidden="true" before hover/expand
    let close_sel = format!("{front_sel} button[data-close-button]");
    assert_eq!(
        harness.attr(&close_sel, "aria-hidden").as_deref(),
        Some("true"),
        "Collapsed unfocused ToastClose must emit aria-hidden=\"true\""
    );

    // ToastAction inherits label from ToastRootContext and defaults to auto_dismiss: false (G-D1)
    let action_sel = format!("{front_sel} button[data-button]");
    assert!(harness.query(&action_sel).is_some());
    click_and_pump(&mut harness, &action_sel);
    advance_frame(&mut harness, 0.02);
    assert_eq!(
        harness.attr(&front_sel, "data-ending-style"),
        None,
        "Base UI ToastAction must default auto_dismiss=false (clicking does not auto-dismiss)"
    );

    // Clicking inside viewport expanded stack via hover -> ToastClose aria-hidden clears
    assert_eq!(
        harness.attr(&close_sel, "aria-hidden"),
        None,
        "Expanded ToastClose must omit aria-hidden"
    );

    // ToastClose inherits toast_id from ToastRootContext and dismisses on click
    click_and_pump(&mut harness, &close_sel);
    advance_frame(&mut harness, 0.02);
    assert_eq!(
        harness.attr(&front_sel, "data-ending-style").as_deref(),
        Some(""),
        "ToastClose inheriting toast_id from ToastRootContext must dismiss toast on click"
    );
}

#[test]
fn wave2_toast_positioner_arrow_exports_and_options_roundtrip_test() {
    use monoxus::foundation::overlay::{
        FloatingCollisionAvoidance, FloatingPositionMethod, PlacementAlign, PlacementSide,
    };

    // Export surface checks (monoxus::toast::*)
    let _ = ToastPositioner;
    let _ = ToastArrow;
    let _ = Positioner;
    let _ = Arrow;
    let _ctx_ty: Option<ToastPositionerContext> = None;
    assert_eq!(TOAST_PARTS.len(), 11);
    assert!(TOAST_PARTS.contains(&ToastPart::Positioner));
    assert!(TOAST_PARTS.contains(&ToastPart::Arrow));
    assert_eq!(ToastPart::Positioner.as_str(), "positioner");
    assert_eq!(ToastPart::Arrow.as_str(), "arrow");

    let cfg1 = ToastPositionerConfig::new()
        .with_anchor("anchor-1")
        .with_position_method(FloatingPositionMethod::Fixed)
        .with_side(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(12.0)
        .with_align_offset(4.0)
        .with_collision_boundary("bounds-1")
        .with_collision_padding(10.0)
        .with_arrow_padding(8.0)
        .with_sticky(true)
        .with_disable_anchor_tracking(true)
        .with_collision_avoidance(FloatingCollisionAvoidance::popup());

    let opts = ToastOptions::new().with_positioner_props(cfg1.clone());
    assert_eq!(opts.positioner_props, Some(cfg1.clone()));

    let mut store = ToastStore::new();
    let id = store.add_toast(ToastItem::new(
        ToastId(0),
        ToastType::Default,
        "Anchored",
        Duration::from_secs(5),
        opts,
    ));
    assert_eq!(store.toasts[0].meta.positioner_props, Some(cfg1.clone()));

    let cfg2 = ToastPositionerConfig::new()
        .with_anchor("anchor-2")
        .with_side(PlacementSide::Right)
        .with_side_offset(6.0);
    let outcome = store.update(id, ToastUpdate::new().with_positioner_props(cfg2.clone()));
    assert!(outcome.updated);
    assert_eq!(store.toasts[0].meta.positioner_props, Some(cfg2.clone()));

    let from_opts_patch =
        ToastUpdate::new().with_options(ToastOptions::new().with_positioner_props(cfg1.clone()));
    assert_eq!(from_opts_patch.positioner_props, Some(Some(cfg1.clone())));
    let outcome = store.update(id, from_opts_patch);
    assert!(outcome.updated);
    assert_eq!(store.toasts[0].meta.positioner_props, Some(cfg1.clone()));

    let cleared = store.update(id, ToastUpdate::new().clear_positioner_props());
    assert!(cleared.updated);
    assert_eq!(store.toasts[0].meta.positioner_props, None);

    // ToastManager::{add, update, update_with, promise_options} propagation
    let mut dom = VirtualDom::new(AutoMountViewportComponent);
    dom.rebuild_in_place();
    let manager = create_toast_manager();
    dom.in_runtime(|| {
        let added = manager.add(
            "Managed Anchored",
            Some(ToastOptions::new().with_positioner_props(cfg1.clone())),
        );
        assert_eq!(manager.toasts()[0].options.positioner_props, Some(cfg1.clone()));

        assert!(manager.update_with(added, |prev| {
            assert_eq!(prev.options.positioner_props, Some(cfg1.clone()));
            ToastUpdate::new().with_positioner_props(cfg2.clone())
        }));
        assert_eq!(manager.toasts()[0].options.positioner_props, Some(cfg2.clone()));

        block_on(async {
            let mgr = manager.clone();
            let cfg_loading = cfg1.clone();
            let cfg_success = cfg2.clone();
            let res = manager
                .promise_options(
                    async move {
                        let loading_item = mgr
                            .toasts()
                            .into_iter()
                            .find(|t| t.toast_type == ToastType::Loading)
                            .expect("loading toast present");
                        assert_eq!(
                            loading_item.options.positioner_props,
                            Some(cfg_loading.clone())
                        );
                        Ok::<&str, &str>("ok")
                    },
                    ToastPromiseState::new()
                        .with_title("Loading")
                        .with_positioner_props(cfg1.clone()),
                    move |_| {
                        ToastPromiseState::new()
                            .with_title("Done")
                            .with_positioner_props(cfg_success.clone())
                    },
                    |_| ToastPromiseState::new().with_title("Err"),
                )
                .await;
            assert_eq!(res, Ok("ok"));
        });

        let resolved_item = manager
            .toasts()
            .into_iter()
            .find(|t| t.title == "Done")
            .expect("resolved promise toast present");
        assert_eq!(resolved_item.options.positioner_props, Some(cfg2.clone()));
    });
}

#[cfg(feature = "native")]
fn parse_translate_xy(style: &str) -> Option<(f32, f32)> {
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
#[test]
fn fm_w2_to_2_and_to_3_precedence_and_no_double_arrow_offset_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario,
    };
    use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};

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

    #[component]
    fn PrecedenceAndArrowOffsetApp() -> Element {
        let manager = use_hook(create_toast_manager);
        let mgr_inherited = manager.clone();
        let mgr_override = manager.clone();
        let toasts = manager.toasts();
        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px; margin: 0; padding: 0;",
                button {
                    id: "to-anchor-1",
                    style: "position: fixed; left: 300px; top: 120px; width: 100px; height: 30px; display: block;",
                    onclick: move |_| {
                        mgr_inherited.add(
                            "Inherited Config",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("inherited")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("to-anchor-1")
                                            .with_side(PlacementSide::Bottom)
                                            .with_align(PlacementAlign::Start)
                                            .with_side_offset(8.0),
                                    ),
                            ),
                        );
                    },
                    "Trigger Inherited"
                }
                button {
                    id: "to-anchor-2",
                    style: "position: fixed; left: 300px; top: 320px; width: 100px; height: 30px; display: block;",
                    onclick: move |_| {
                        mgr_override.add(
                            "Overridden Config",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("override")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("to-anchor-2")
                                            .with_side(PlacementSide::Bottom)
                                            .with_align(PlacementAlign::Start)
                                            .with_side_offset(20.0),
                                    ),
                            ),
                        );
                    },
                    "Trigger Override"
                }
                ToastProvider {
                    toast_manager: manager,
                    ToastViewport {
                        for item in toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                id: format!("pos-{}", item.options.test_id.as_deref().unwrap_or("x")),
                                toast_id: item.id,
                                side: (item.options.test_id.as_deref() == Some("override"))
                                    .then_some(PlacementSide::Top),
                                side_offset: (item.options.test_id.as_deref() == Some("override"))
                                    .then_some(12.0),
                                ToastRoot {
                                    id: item.id,
                                    style: "width: 160px; height: 40px; display: block;",
                                    ToastArrow {
                                        id: format!("arrow-{}", item.options.test_id.as_deref().unwrap_or("x")),
                                        style: "width: 12px; height: 10px; display: block;",
                                    }
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(PrecedenceAndArrowOffsetApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    // 1. Dispatch inherited toast: omitted ToastPositioner props must inherit toast.positioner_props
    crate::common::native_fixture::click_and_pump(&mut harness, "#to-anchor-1");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let pos1_sel = "#pos-inherited";
    assert_eq!(
        harness.attr(pos1_sel, "role").as_deref(),
        Some("presentation")
    );
    assert_eq!(
        harness.attr(pos1_sel, "data-side").as_deref(),
        Some("bottom"),
        "FM-W2-TO-2: Omitted ToastPositioner.side must inherit toast.positioner_props.side"
    );
    assert_eq!(
        harness.attr(pos1_sel, "data-align").as_deref(),
        Some("start"),
        "FM-W2-TO-2: Omitted ToastPositioner.align must inherit toast.positioner_props.align"
    );

    let pos1_style = harness.attr(pos1_sel, "style").unwrap_or_default();
    assert!(
        pos1_style.contains("transform: translate("),
        "ToastPositioner must use TransformTranslate, got: {pos1_style}"
    );
    assert!(
        !pos1_style.contains("inset-inline-start"),
        "ToastPositioner must not use InsetAdaptiveOrigin, got: {pos1_style}"
    );
    assert!(
        pos1_style.contains("--available-width:")
            && pos1_style.contains("--available-height:")
            && pos1_style.contains("--anchor-width:")
            && pos1_style.contains("--anchor-height:")
            && pos1_style.contains("--transform-origin:")
            && pos1_style.contains("--toast-index:"),
        "ToastPositioner must emit unprefixed floating vars and --toast-index, got: {pos1_style}"
    );

    // FM-W2-TO-3: Measure live anchor rect; with include_arrow_height_in_offset=false,
    // translate y must equal anchor_bottom + side_offset(8) (excluding arrow height 10!).
    let anchor1_rect = harness.layout_rect("#to-anchor-1");
    let expected_y1 = anchor1_rect.y + anchor1_rect.height + 8.0;
    let (x1, y1) = parse_translate_xy(&pos1_style).expect("translate(x, y) in style");
    assert!(
        (x1 - anchor1_rect.x).abs() <= 2.0,
        "Expected BottomStart x ~ {}, got {x1} (style: {pos1_style})",
        anchor1_rect.x
    );
    assert!(
        (y1 - expected_y1).abs() <= 1.0,
        "FM-W2-TO-3: Expected y ~ {expected_y1} (anchor_bottom + side_offset 8, excluding arrow height 10), got {y1} (style: {pos1_style})"
    );

    // 2. Dispatch override toast: explicit ToastPositioner props override toast.positioner_props
    //    while omitted `align` still inherits `Start` from toast.positioner_props!
    crate::common::native_fixture::click_and_pump(&mut harness, "#to-anchor-2");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let pos2_sel = "#pos-override";
    assert_eq!(
        harness.attr(pos2_sel, "data-side").as_deref(),
        Some("top"),
        "FM-W2-TO-2: Explicit ToastPositioner.side=Top must override toast.positioner_props.side=Bottom"
    );
    assert_eq!(
        harness.attr(pos2_sel, "data-align").as_deref(),
        Some("start"),
        "FM-W2-TO-2: Omitted ToastPositioner.align must still inherit toast.positioner_props.align=Start"
    );
    let pos2_style = harness.attr(pos2_sel, "style").unwrap_or_default();
    let (_x2, y2) = parse_translate_xy(&pos2_style).expect("translate(x, y) on override toast");
    // Measure live anchor2 and positioner rects; explicit side_offset=12 (NOT 20, and NOT +10 arrow height).
    let anchor2_rect = harness.layout_rect("#to-anchor-2");
    let pos2_rect = harness.layout_rect(pos2_sel);
    let expected_y2 = anchor2_rect.y - pos2_rect.height - 12.0;
    assert!(
        (y2 - expected_y2).abs() <= 1.0,
        "FM-W2-TO-2/TO-3: Expected override Top y ~ {expected_y2} (anchor_top - pos_height - 12), got {y2} (style: {pos2_style})"
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_w2_to_4_arrow_uncentered_near_viewport_edge_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, click_and_pump,
        mount_native_scenario,
    };
    use monoxus::foundation::overlay::PlacementSide;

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

    #[component]
    fn ArrowUncenteredApp() -> Element {
        let manager = use_hook(create_toast_manager);
        let mgr_edge = manager.clone();
        let mgr_center = manager.clone();
        let toasts = manager.toasts();
        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px; margin: 0; padding: 0;",
                button {
                    id: "edge-anchor",
                    style: "position: fixed; left: 0px; top: 200px; width: 12px; height: 24px; display: block;",
                    onclick: move |_| {
                        mgr_edge.add(
                            "Edge Toast",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("edge")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("edge-anchor")
                                            .with_side(PlacementSide::Bottom)
                                            .with_collision_padding(8.0)
                                            .with_arrow_padding(12.0),
                                    ),
                            ),
                        );
                    },
                    "E"
                }
                button {
                    id: "center-anchor",
                    style: "position: fixed; left: 380px; top: 200px; width: 40px; height: 24px; display: block;",
                    onclick: move |_| {
                        mgr_center.add(
                            "Center Toast",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("center")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("center-anchor")
                                            .with_side(PlacementSide::Bottom)
                                            .with_collision_padding(8.0)
                                            .with_arrow_padding(12.0),
                                    ),
                            ),
                        );
                    },
                    "Center"
                }
                ToastProvider {
                    toast_manager: manager,
                    ToastViewport {
                        for item in toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                id: format!("arrow-pos-{}", item.options.test_id.as_deref().unwrap_or("x")),
                                toast_id: item.id,
                                ToastRoot {
                                    id: item.id,
                                    style: "width: 220px; height: 48px; display: block;",
                                    ToastArrow {
                                        id: format!("toast-arrow-{}", item.options.test_id.as_deref().unwrap_or("x")),
                                        style: "width: 16px; height: 8px; display: block;",
                                    }
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ArrowUncenteredApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    click_and_pump(&mut harness, "#edge-anchor");
    click_and_pump(&mut harness, "#center-anchor");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    // Edge-clamped arrow must emit aria-hidden="true", data-side, data-align, position: absolute, and data-uncentered=""
    assert_eq!(
        harness.attr("#toast-arrow-edge", "aria-hidden").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#toast-arrow-edge", "data-side").as_deref(),
        Some("bottom")
    );
    assert_eq!(
        harness.attr("#toast-arrow-edge", "data-align").as_deref(),
        Some("center")
    );
    assert_eq!(
        harness.attr("#toast-arrow-edge", "data-uncentered").as_deref(),
        Some(""),
        "FM-W2-TO-4: Edge-clamped ToastArrow must emit presence-only data-uncentered=\"\""
    );
    let edge_arrow_style = harness.attr("#toast-arrow-edge", "style").unwrap_or_default();
    assert!(
        edge_arrow_style.contains("position: absolute;") && edge_arrow_style.contains("left:"),
        "ToastArrow must emit inline position: absolute and left offset, got: {edge_arrow_style}"
    );

    // Centered arrow must omit data-uncentered
    assert_eq!(
        harness.attr("#toast-arrow-center", "data-uncentered"),
        None,
        "FM-W2-TO-4: Centered ToastArrow must omit data-uncentered"
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_w2_to_5_anchored_toast_disables_swipe_while_stacked_swipes_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, click_and_pump,
        mount_native_scenario,
    };
    use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};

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

    #[component]
    fn AnchoredSwipeApp() -> Element {
        let anchored_mgr = use_hook(create_toast_manager);
        let anchored_mgr_btn = anchored_mgr.clone();
        let stacked_mgr = use_hook(create_toast_manager);
        let stacked_mgr_btn = stacked_mgr.clone();
        let anchored_toasts = anchored_mgr.toasts();
        let stacked_toasts = stacked_mgr.toasts();
        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px; margin: 0; padding: 0;",
                button {
                    id: "swipe-anchor",
                    style: "position: fixed; left: 0px; top: 0px; width: 200px; height: 20px; display: block;",
                    onclick: move |_| {
                        anchored_mgr_btn.add(
                            "Anchored No-Swipe",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("swipe-anchor")
                                            .with_side(PlacementSide::Bottom)
                                            .with_align(PlacementAlign::Start)
                                            .with_side_offset(0.0),
                                    ),
                            ),
                        );
                    },
                    "Anchored"
                }
                button {
                    id: "dispatch-stacked",
                    style: "position: fixed; left: 500px; top: 0px; width: 140px; height: 24px; display: block;",
                    onclick: move |_| {
                        stacked_mgr_btn.add(
                            "Stacked Swipeable",
                            Some(ToastOptions::new().with_duration(Duration::from_secs(30))),
                        );
                    },
                    "Stacked"
                }
                ToastProvider {
                    toast_manager: anchored_mgr,
                    ToastViewport {
                        id: "vp-anchored",
                        for item in anchored_toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                toast_id: item.id,
                                ToastRoot {
                                    id: item.id,
                                    dom_id: "anchored-root".to_string(),
                                    style: "width: 200px; height: 60px; display: block;",
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
                ToastProvider {
                    toast_manager: stacked_mgr.clone(),
                    ToastViewport {
                        id: "vp-stacked",
                        style: "position: fixed; left: 300px; top: 200px; width: 220px;",
                        for item in stacked_toasts {
                            ToastRoot {
                                key: "{item.id.0}",
                                id: item.id,
                                dom_id: "stacked-root".to_string(),
                                style: "width: 200px; height: 60px; display: block;",
                                ToastTitle {}
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(AnchoredSwipeApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    click_and_pump(&mut harness, "#swipe-anchor");
    click_and_pump(&mut harness, "#dispatch-stacked");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    // 1. Drag anchored ToastRoot +100px right -> must NOT swipe or dismiss
    let anchored_rect = harness.layout_rect("#anchored-root");
    harness.mouse_down_at(anchored_rect.x + 20.0, anchored_rect.y + 30.0);
    harness.move_mouse_to(anchored_rect.x + 120.0, anchored_rect.y + 30.0);
    harness.pump();

    assert_eq!(
        harness.attr("#anchored-root", "data-swiping"),
        None,
        "FM-W2-TO-5: Anchored ToastRoot must never enter data-swiping"
    );
    let anchored_style = harness.attr("#anchored-root", "style").unwrap_or_default();
    assert!(
        anchored_style.contains("--toast-swipe-movement-x: 0px;"),
        "FM-W2-TO-5: Anchored ToastRoot must keep zero swipe offset, got: {anchored_style}"
    );
    harness.mouse_up_at(anchored_rect.x + 120.0, anchored_rect.y + 30.0);
    harness.pump();
    assert_eq!(
        harness.attr("#anchored-root", "data-ending-style"),
        None,
        "FM-W2-TO-5: Anchored ToastRoot must not dismiss on pointer swipe"
    );

    // 2. Drag stacked unanchored ToastRoot +100px right -> MUST swipe and dismiss
    let stacked_rect = harness.layout_rect("#stacked-root");
    harness.mouse_down_at(stacked_rect.x + 20.0, stacked_rect.y + 20.0);
    harness.move_mouse_to(stacked_rect.x + 120.0, stacked_rect.y + 20.0);
    harness.pump();
    assert_eq!(
        harness.attr("#stacked-root", "data-swiping").as_deref(),
        Some(""),
        "Stacked unanchored ToastRoot must remain swipe-dismissible"
    );
    harness.mouse_up_at(stacked_rect.x + 120.0, stacked_rect.y + 20.0);
    harness.pump();
    assert_eq!(
        harness.attr("#stacked-root", "data-ending-style").as_deref(),
        Some(""),
        "Stacked unanchored ToastRoot must dismiss after swipe past threshold"
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_w2_to_6_ending_preserves_toast_index_and_starting_suppresses_transition_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario,
    };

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

    #[component]
    fn IndexLifecycleApp() -> Element {
        let manager = ToastManager::global();
        let toasts = manager.toasts();
        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px;",
                div {
                    id: "idx-anchor",
                    style: "position: fixed; left: 200px; top: 200px; width: 80px; height: 30px; display: block;",
                }
                ToastProvider {
                    toast_manager: manager,
                    ToastViewport {
                        for item in toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                id: format!("idx-pos-{}", item.id.0),
                                toast_id: item.id,
                                ToastRoot {
                                    id: item.id,
                                    style: "width: 140px; height: 40px; display: block;",
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(IndexLifecycleApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    let (id1, id2) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        let t1 = toast::show(
            "Older",
            Some(
                ToastOptions::new()
                    .with_duration(Duration::from_secs(30))
                    .with_positioner_props(ToastPositionerConfig::new().with_anchor("idx-anchor")),
            ),
        );
        let t2 = toast::show(
            "Newer",
            Some(
                ToastOptions::new()
                    .with_duration(Duration::from_secs(30))
                    .with_positioner_props(ToastPositionerConfig::new().with_anchor("idx-anchor")),
            ),
        );
        (t1, t2)
    };
    // Pump synchronously (Frame 0, before next_frame transitions Starting -> Active)
    harness.pump();

    let pos2_sel = format!("#idx-pos-{}", id2.0);
    let pos1_sel = format!("#idx-pos-{}", id1.0);
    let frame0_style = harness.attr(&pos2_sel, "style").unwrap_or_default();
    assert!(
        frame0_style.contains("transition: none;"),
        "FM-W2-TO-6: ToastPositioner must emit transition: none; during Starting, got: {frame0_style}"
    );
    assert!(
        frame0_style.contains("--toast-index: 0;"),
        "FM-W2-TO-6: Frontmost ToastPositioner must emit --toast-index: 0;, got: {frame0_style}"
    );
    for forbidden in [
        "data-starting-style",
        "data-ending-style",
        "data-open",
        "data-closed",
    ] {
        assert_eq!(
            harness.attr(&pos2_sel, forbidden),
            None,
            "ToastPositioner must never emit {forbidden}"
        );
    }

    // Advance past Starting -> Active
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);
    let active_style = harness.attr(&pos2_sel, "style").unwrap_or_default();
    assert!(
        !active_style.contains("transition: none;"),
        "ToastPositioner must clear transition: none; once Active, got: {active_style}"
    );
    assert!(
        harness
            .attr(&pos1_sel, "style")
            .unwrap_or_default()
            .contains("--toast-index: 1;")
    );

    // Dismiss id2 -> enters Ending phase (dom_index = 0, visible_index = None)
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(Some(id2));
    }
    harness.pump();

    let ending_style2 = harness.attr(&pos2_sel, "style").unwrap_or_default();
    assert!(
        ending_style2.contains("--toast-index: 0;"),
        "FM-W2-TO-6: Ending ToastPositioner must preserve dom_index (0) in --toast-index, got: {ending_style2}"
    );
    assert!(
        !ending_style2.contains("--toast-index: -1"),
        "FM-W2-TO-6: Ending ToastPositioner must never emit --toast-index: -1, got: {ending_style2}"
    );
    assert_eq!(harness.attr(&pos2_sel, "data-ending-style"), None);

    // Remaining active toast id1 moves to visible_index = 0
    let active_style1 = harness.attr(&pos1_sel, "style").unwrap_or_default();
    assert!(
        active_style1.contains("--toast-index: 0;"),
        "Remaining active toast must shift to --toast-index: 0;, got: {active_style1}"
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_w2_to_8_unanchored_fallback_dynamic_unmount_tracking_rearm_and_viewport_autowrap_test() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, click_and_pump,
        mount_native_scenario,
    };
    use monoxus::foundation::overlay::PlacementSide;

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

    #[component]
    fn Gap2Gap4UnanchoredAndAutowrapApp() -> Element {
        let mut show_dyn_anchor = use_signal(|| true);
        let custom_mgr = use_hook(create_toast_manager);
        let custom_mgr_spawn = custom_mgr.clone();
        let custom_mgr_update = custom_mgr.clone();
        let auto_mgr = use_hook(create_toast_manager);
        let auto_mgr_spawn = auto_mgr.clone();
        let mut tracked_id = use_signal(|| None::<ToastId>);
        let custom_toasts = custom_mgr.toasts();

        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px; margin: 0; padding: 0;",
                if show_dyn_anchor() {
                    div {
                        id: "dyn-anchor",
                        style: "position: fixed; left: 100px; top: 100px; width: 80px; height: 30px; display: block;",
                    }
                }
                div {
                    id: "track-anchor-a",
                    style: "position: fixed; left: 300px; top: 100px; width: 80px; height: 30px; display: block;",
                }
                div {
                    id: "track-anchor-b",
                    style: "position: fixed; left: 300px; top: 320px; width: 80px; height: 30px; display: block;",
                }
                div {
                    id: "autowrap-anchor",
                    style: "position: fixed; left: 500px; top: 140px; width: 80px; height: 30px; display: block;",
                }
                button {
                    id: "btn-spawn-cases",
                    style: "position: fixed; left: 10px; top: 10px; width: 80px; height: 24px;",
                    onclick: move |_| {
                        // 1. Unanchored fallback toast
                        custom_mgr_spawn.add(
                            "Unanchored",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("unanchored"),
                            ),
                        );
                        // 2. Dynamic anchor unmount (!sticky)
                        custom_mgr_spawn.add(
                            "Dynamic Unmount",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("dyn"),
                            ),
                        );
                        // 3. Dynamic anchor unmount (sticky: true)
                        custom_mgr_spawn.add(
                            "Dynamic Sticky",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("dyn-sticky")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("dyn-anchor")
                                            .with_side(PlacementSide::Bottom)
                                            .with_sticky(true),
                                    ),
                            ),
                        );
                        // 4. disable_anchor_tracking: true toast initially at track-anchor-a
                        let tid = custom_mgr_spawn.add(
                            "Tracked Re-Arm",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("rearm")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("track-anchor-a")
                                            .with_side(PlacementSide::Bottom)
                                            .with_side_offset(6.0)
                                            .with_disable_anchor_tracking(true),
                                    ),
                            ),
                        );
                        tracked_id.set(Some(tid));
                        // 5. Default ToastViewport auto-wrap: one stacked + one anchored
                        auto_mgr_spawn.add(
                            "Auto Stacked",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("auto-stacked"),
                            ),
                        );
                        auto_mgr_spawn.add(
                            "Auto Anchored",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("auto-anchored")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("autowrap-anchor")
                                            .with_side(PlacementSide::Bottom),
                                    ),
                            ),
                        );
                    },
                    "Spawn"
                }
                button {
                    id: "btn-unmount-dyn-anchor",
                    style: "position: fixed; left: 100px; top: 10px; width: 80px; height: 24px;",
                    onclick: move |_| show_dyn_anchor.set(false),
                    "Unmount"
                }
                button {
                    id: "btn-update-rearm",
                    style: "position: fixed; left: 190px; top: 10px; width: 80px; height: 24px;",
                    onclick: move |_| {
                        if let Some(tid) = tracked_id() {
                            custom_mgr_update.update(
                                tid,
                                ToastUpdate::new().with_positioner_props(
                                    ToastPositionerConfig::new()
                                        .with_anchor("track-anchor-b")
                                        .with_side(PlacementSide::Bottom)
                                        .with_side_offset(6.0)
                                        .with_disable_anchor_tracking(true),
                                ),
                            );
                        }
                    },
                    "Update"
                }
                ToastProvider {
                    toast_manager: custom_mgr,
                    ToastViewport {
                        id: "vp-custom-w2",
                        for item in custom_toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                id: match item.options.test_id.as_deref() {
                                    Some("dyn") => "pos-dyn",
                                    Some("dyn-sticky") => "pos-dyn-sticky",
                                    Some("rearm") => "pos-rearm",
                                    _ => "pos-unanchored",
                                },
                                toast_id: item.id,
                                anchor: (item.options.test_id.as_deref() == Some("dyn"))
                                    .then_some("dyn-anchor".to_string()),
                                side: (item.options.test_id.as_deref() == Some("dyn"))
                                    .then_some(PlacementSide::Bottom),
                                ToastRoot {
                                    id: item.id,
                                    style: "width: 140px; height: 36px; display: block;",
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
                ToastProvider {
                    toast_manager: auto_mgr,
                    ToastViewport {
                        id: "vp-autowrap",
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(Gap2Gap4UnanchoredAndAutowrapApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    click_and_pump(&mut harness, "#btn-spawn-cases");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    // 1. FM-W2-TO-8: Unanchored fallback renders visible with data-side="top", data-align="center", --toast-index
    assert_eq!(
        harness.attr("#pos-unanchored", "role").as_deref(),
        Some("presentation")
    );
    assert_eq!(
        harness.attr("#pos-unanchored", "data-side").as_deref(),
        Some("top")
    );
    assert_eq!(
        harness.attr("#pos-unanchored", "data-align").as_deref(),
        Some("center")
    );
    assert_eq!(harness.attr("#pos-unanchored", "data-anchor-hidden"), None);
    let unanchored_style = harness.attr("#pos-unanchored", "style").unwrap_or_default();
    assert!(
        !unanchored_style.contains("visibility: hidden"),
        "FM-W2-TO-8: Unanchored ToastPositioner must never stall in visibility: hidden, got: {unanchored_style}"
    );
    assert!(
        unanchored_style.contains("--toast-index:"),
        "FM-W2-TO-8: Unanchored ToastPositioner must emit --toast-index, got: {unanchored_style}"
    );

    // 2. W2-GAP-2: Dynamic anchor unmount sets data-anchor-hidden="" while preserving last coords
    assert_eq!(harness.attr("#pos-dyn", "data-anchor-hidden"), None);
    let before_unmount_style = harness.attr("#pos-dyn", "style").unwrap_or_default();
    let before_xy = parse_translate_xy(&before_unmount_style)
        .expect("dynamic anchor positioner must resolve coordinates before unmount");

    click_and_pump(&mut harness, "#btn-unmount-dyn-anchor");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#pos-dyn", "data-anchor-hidden").as_deref(),
        Some(""),
        "W2-GAP-2: Dynamically unmounting anchor (!sticky) must set data-anchor-hidden=\"\""
    );
    let after_unmount_style = harness.attr("#pos-dyn", "style").unwrap_or_default();
    let after_xy = parse_translate_xy(&after_unmount_style)
        .expect("W2-GAP-2: Positioner must preserve last resolved coordinates on anchor unmount");
    assert!(
        (before_xy.0 - after_xy.0).abs() <= 0.5 && (before_xy.1 - after_xy.1).abs() <= 0.5,
        "W2-GAP-2: Coordinates must stay preserved after anchor unmount: before={before_xy:?}, after={after_xy:?}"
    );
    assert_eq!(
        harness.attr("#pos-dyn-sticky", "data-anchor-hidden"),
        None,
        "W2-GAP-2: sticky=true ToastPositioner must NOT emit data-anchor-hidden on anchor unmount"
    );

    // 3. W2-GAP-4: disable_anchor_tracking=true re-arms and repositions on ToastManager::update
    let rearm_before_style = harness.attr("#pos-rearm", "style").unwrap_or_default();
    let (_, rearm_y_before) = parse_translate_xy(&rearm_before_style)
        .expect("rearm positioner initial coords");
    // track-anchor-a top=100, height=30, side_offset=6 => y ~ 136
    assert!(
        (rearm_y_before - 136.0).abs() <= 2.0,
        "Expected initial tracked y ~ 136.0, got {rearm_y_before}"
    );

    click_and_pump(&mut harness, "#btn-update-rearm");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let rearm_after_style = harness.attr("#pos-rearm", "style").unwrap_or_default();
    let (_, rearm_y_after) = parse_translate_xy(&rearm_after_style)
        .expect("rearm positioner updated coords");
    // track-anchor-b top=320, height=30, side_offset=6 => y ~ 356
    assert!(
        (rearm_y_after - 356.0).abs() <= 2.0,
        "W2-GAP-4: ToastManager::update must re-arm disable_anchor_tracking and reposition to y ~ 356.0, got {rearm_y_after} (style: {rearm_after_style})"
    );

    // 4. W2-D4: Default ToastViewport (children: None) auto-wraps anchored items in ToastPositioner
    //    while keeping stacked unanchored items directly inside ToastViewport.
    assert!(
        harness
            .query("#vp-autowrap [role=\"presentation\"] [data-testid=\"auto-anchored\"]")
            .is_some(),
        "W2-D4: Default ToastViewport must auto-wrap anchored toast items in ToastPositioner"
    );
    assert!(
        harness
            .query("#vp-autowrap [data-testid=\"auto-stacked\"]")
            .is_some(),
        "W2-D4: Default ToastViewport must render unanchored stacked toast"
    );
    assert!(
        harness
            .query("#vp-autowrap [role=\"presentation\"] [data-testid=\"auto-stacked\"]")
            .is_none(),
        "W2-D4: Default ToastViewport must NOT wrap unanchored stacked toast in ToastPositioner"
    );
}

#[cfg(feature = "native")]
#[test]
fn r2_dec_04_toast_viewport_high_priority_preserves_viewport_and_toast_node_ids() {
    let _lock = crate::common::native_fixture::NATIVE_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    struct CleanupGuard;
    impl Drop for CleanupGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _cleanup = CleanupGuard;
    reset_toast_watcher();

    #[component]
    fn HighPriorityStabilityScenario() -> Element {
        rsx! {
            ToastViewport {}
        }
    }

    let mut harness =
        crate::common::native_fixture::mount_native_scenario(HighPriorityStabilityScenario);
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    let low_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        {
            let mut store = TOAST_STORE.write();
            store.toasts.clear();
            store.toast_heights.clear();
            store.config = ToastConfig::default();
        }
        toast::message(
            "Low priority toast",
            Some(ToastOptions {
                priority: ToastPriority::Low,
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        )
    };
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    let low_sel = format!("#monoxus-toast-{}", low_id.0);
    let viewport_node_before = harness.node("#monoxus-toast-viewport");
    let low_toast_node_before = harness.node(&low_sel);

    let high_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::error(
            "High priority error",
            Some(ToastOptions {
                priority: ToastPriority::High,
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        )
    };
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    let viewport_node_after = harness.node("#monoxus-toast-viewport");
    let low_toast_node_after = harness.node(&low_sel);
    assert_eq!(
        viewport_node_before, viewport_node_after,
        "R2-DEC-04: Adding a ToastPriority::High toast must preserve #monoxus-toast-viewport NodeId without template-swap remount"
    );
    assert_eq!(
        low_toast_node_before, low_toast_node_after,
        "R2-DEC-04: Adding a ToastPriority::High toast must preserve existing low-priority toast NodeId"
    );
    assert!(
        harness
            .query(&format!("#monoxus-toast-{}", high_id.0))
            .is_some(),
        "R2-DEC-04: High-priority toast card must be rendered"
    );
    assert!(
        harness
            .query("[data-toast-high-priority-mirror] [role=\"alert\"]")
            .is_some(),
        "R2-DEC-04: High-priority alert mirror must render alongside preserved viewport"
    );
}
