#![allow(unused_imports)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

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



#[cfg(feature = "native")]
#[test]
fn fm_t5_base_ui_zero_sonner_leak_and_opt_in_compat_toast_isolation_test() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario};
    use monoxus::compat::toast::{SONNER_DEFAULT_AUTO_DISMISS, SONNER_DEFAULT_DURATION, SONNER_DEFAULT_HOTKEY, SONNER_DEFAULT_SWIPE_THRESHOLD, SonnerCompat, sonner_default_toast_config};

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
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, click_and_pump, mount_native_scenario};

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
