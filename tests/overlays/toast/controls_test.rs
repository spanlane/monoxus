#![allow(unused_imports)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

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
