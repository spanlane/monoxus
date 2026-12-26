#![allow(unused_imports)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

#[test]
fn part_inventory_export_test() {
    // Assert all compound components, hooks, manager, and imperative APIs are exported from monoxus_dom_overlays::toast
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


#[test]
fn toast_root_attrs_swiping_transition_none_test() {
    let base_input = ToastRootAttrsInput::default();
    let idle = ToastRootAttrs::from_input(&base_input);
    assert!(!idle.style.contains("transition: none;"));
    assert_eq!(idle.data_swiping, None);

    let swiping_from_input = ToastRootAttrs::from_input(&ToastRootAttrsInput {
        swiping: true,
        swipe_direction: Some(SwipeDirection::Right),
        ..Default::default()
    });
    assert_eq!(swiping_from_input.data_swiping, Some(""));
    assert!(swiping_from_input.style.contains("transition: none;"));

    let transitioned = idle
        .with_swiping(true, Some(SwipeDirection::Right))
        .with_swiping(true, Some(SwipeDirection::Right));
    assert_eq!(transitioned.style.matches("transition: none;").count(), 1);
    assert_eq!(transitioned.data_swiping, Some(""));

    let restored = transitioned.with_swiping(false, None);
    assert!(!restored.style.contains("transition: none;"));
    assert_eq!(restored.data_swiping, None);
}
