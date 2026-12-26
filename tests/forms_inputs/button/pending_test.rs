use std::{cell::RefCell, rc::Rc, time::Duration};

use dioxus::prelude::*;
use monoxus::*;
use monoxus_dom_forms::button;

use crate::common::vdom::{flush_vdom, mount_with_props};

#[allow(dead_code)]
fn poll_once<F: std::future::Future>(fut: F) {
    let waker = std::task::Waker::noop();
    let mut cx = std::task::Context::from_waker(waker);
    let mut fut = std::pin::pin!(fut);
    let _ = std::pin::Pin::as_mut(&mut fut).poll(&mut cx);
}

#[allow(dead_code)]
fn pump_vdom(dom: &mut VirtualDom) {
    for _ in 0..4 {
        poll_once(dom.wait_for_work());
        flush_vdom(dom);
    }
}

#[allow(dead_code)]
fn extract_attr(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if attr.name != name {
            return None;
        }
        match &attr.value {
            dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
            dioxus::core::AttributeValue::Int(i) => Some(i.to_string()),
            dioxus::core::AttributeValue::Float(f) => Some(f.to_string()),
            dioxus::core::AttributeValue::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    })
}

#[allow(dead_code)]
fn has_attr(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|attr| attr.name == name)
}

#[derive(Clone)]
struct PtrSlot<T>(Rc<RefCell<T>>);

impl<T> PartialEq for PtrSlot<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> PtrSlot<T> {
    fn new(value: T) -> Self {
        Self(Rc::new(RefCell::new(value)))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct PendingButtonAttrsSnap {
    aria_busy: Option<String>,
    aria_disabled: Option<String>,
    data_pending: Option<String>,
    has_disabled_attr: bool,
}

#[component]
fn PendingButtonsAnnouncerApp(attrs_out: PtrSlot<PendingButtonAttrsSnap>) -> Element {
    rsx! {
        div {
            // 1. Default announcement ("Loading") + attribute inspection
            button::Button {
                id: "pending-default",
                pending: true,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    *attrs_out.0.borrow_mut() = PendingButtonAttrsSnap {
                        aria_busy: extract_attr(&attrs, "aria-busy"),
                        aria_disabled: extract_attr(&attrs, "aria-disabled"),
                        data_pending: extract_attr(&attrs, "data-pending"),
                        has_disabled_attr: has_attr(&attrs, "disabled"),
                    };
                    rsx! { button { ..attrs, "Submit" } }
                }),
                "Submit"
            }
            // 2. Custom announcement
            button::Button {
                id: "pending-custom",
                pending: true,
                pending_announcement: "Saving profile",
                "Save"
            }
            // 3. Explicit empty announcement -> stays silent
            button::Button {
                id: "pending-silent",
                pending: true,
                pending_announcement: String::new(),
                "Silent"
            }
        }
    }
}

#[test]
fn item7_pending_button_attributes_and_delayed_polite_announcements() {
    assert_eq!(
        foundation::announce::LIVE_ANNOUNCER_ID,
        "monoxus-live-announcer"
    );

    let guard = foundation::announce::capture_announcements();
    let attrs_out = PtrSlot::new(PendingButtonAttrsSnap::default());

    let mut dom = mount_with_props(
        PendingButtonsAnnouncerApp,
        PendingButtonsAnnouncerAppProps {
            attrs_out: attrs_out.clone(),
        },
    );
    pump_vdom(&mut dom);

    // Pending attributes verified immediately: aria-busy="true", aria-disabled="true",
    // data-pending="", and NO HTML disabled attribute.
    {
        let snap = attrs_out.0.borrow();
        assert_eq!(snap.aria_busy.as_deref(), Some("true"));
        assert_eq!(snap.aria_disabled.as_deref(), Some("true"));
        assert_eq!(snap.data_pending.as_deref(), Some(""));
        assert!(
            !snap.has_disabled_attr,
            "pending button must omit HTML disabled attribute to remain focusable"
        );
    }

    // Before 1000ms elapses, zero announcements have fired.
    assert!(
        guard.messages().is_empty(),
        "announcements must not fire before 1000ms"
    );

    // After >= 1000ms continuous pending, default ("Loading") and custom ("Saving profile")
    // announce via the shared polite announcer while empty pending_announcement stays silent.
    std::thread::sleep(Duration::from_millis(1100));
    pump_vdom(&mut dom);

    let mut msgs = guard.take();
    msgs.sort();
    assert_eq!(
        msgs,
        vec!["Loading".to_string(), "Saving profile".to_string()]
    );
}

#[derive(Clone, Default)]
struct CancelPendingControl {
    pending_a: Option<Signal<bool>>,
    mount_b: Option<Signal<bool>>,
}

#[component]
fn CancelPendingBeforeThresholdApp(ctl: PtrSlot<CancelPendingControl>) -> Element {
    let pending_a = use_signal(|| true);
    let mount_b = use_signal(|| true);
    {
        let mut c = ctl.0.borrow_mut();
        c.pending_a = Some(pending_a);
        c.mount_b = Some(mount_b);
    }

    rsx! {
        div {
            button::Button {
                id: "cancel-settle-btn",
                pending: pending_a(),
                "Settles Early"
            }
            if mount_b() {
                button::Button {
                    id: "cancel-unmount-btn",
                    pending: true,
                    "Unmounts Early"
                }
            }
        }
    }
}

#[test]
fn item7_pending_button_settle_and_unmount_before_1000ms_cancel_announcements() {
    let guard = foundation::announce::capture_announcements();
    let ctl = PtrSlot::new(CancelPendingControl::default());

    let mut dom = mount_with_props(
        CancelPendingBeforeThresholdApp,
        CancelPendingBeforeThresholdAppProps { ctl: ctl.clone() },
    );
    pump_vdom(&mut dom);
    assert!(guard.messages().is_empty());

    // Settle Button A and unmount Button B well before 1000ms.
    let mut pending_a = ctl.0.borrow().pending_a.expect("pending_a");
    let mut mount_b = ctl.0.borrow().mount_b.expect("mount_b");
    dom.in_scope(ScopeId::ROOT, || {
        pending_a.set(false);
        mount_b.set(false);
    });
    pump_vdom(&mut dom);

    std::thread::sleep(Duration::from_millis(1100));
    pump_vdom(&mut dom);

    assert!(
        guard.messages().is_empty(),
        "settling or unmounting before 1000ms must cancel pending announcement timers, got {:?}",
        guard.messages()
    );
}

#[cfg(feature = "native")]
mod native_tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    use dioxus::prelude::*;
    use keyboard_types::{Code, Key, NamedKey};
    use monoxus_dom_forms::button;

    use crate::common::native_fixture::*;
    use crate::common::vdom::clear_active_overlay_stack;

    #[component]
    fn NativePendingButtonInteractionApp(
        click_count: Rc<Cell<u32>>,
        press_count: Rc<Cell<u32>>,
        tab_key_seen: Rc<Cell<bool>>,
        async_action_calls: Rc<Cell<u32>>,
    ) -> Element {
        let clicks = click_count.clone();
        let presses = press_count.clone();
        let tab_seen = tab_key_seen;
        let action_calls = async_action_calls;

        rsx! {
            div {
                style: "display: flex; flex-direction: column; gap: 12px; padding: 16px;",
                button::Button {
                    id: "native-pending-btn",
                    style: "width: 140px; height: 40px;",
                    pending: true,
                    on_click: move |_| {
                        clicks.set(clicks.get() + 1);
                    },
                    on_press: move |_| {
                        presses.set(presses.get() + 1);
                    },
                    on_key_down: move |evt: KeyboardEvent| {
                        if evt.key() == Key::Named(NamedKey::Tab) {
                            tab_seen.set(true);
                        }
                    },
                    "Pending Action"
                }
                button::Button {
                    id: "native-async-action-btn",
                    style: "width: 140px; height: 40px;",
                    on_action: button::AsyncButtonAction::new(move |_| {
                        action_calls.set(action_calls.get() + 1);
                        async {
                            futures_timer::Delay::new(Duration::from_millis(200)).await;
                        }
                    }),
                    "Run Async Action"
                }
                button {
                    id: "native-after-btn",
                    style: "width: 140px; height: 40px;",
                    "Next Button"
                }
            }
        }
    }

    #[test]
    fn native_pending_button_suppresses_click_and_activation_keys_while_allowing_tab_and_focus() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        clear_active_overlay_stack();

        let click_count = Rc::new(Cell::new(0u32));
        let press_count = Rc::new(Cell::new(0u32));
        let tab_key_seen = Rc::new(Cell::new(false));
        let async_action_calls = Rc::new(Cell::new(0u32));

        let mut harness = mount_native_scenario_with_props(
            NativePendingButtonInteractionApp,
            NativePendingButtonInteractionAppProps {
                click_count: click_count.clone(),
                press_count: press_count.clone(),
                tab_key_seen: tab_key_seen.clone(),
                async_action_calls: async_action_calls.clone(),
            },
        );

        {
            let base = harness.base();
            let node = base.get_node(harness.node("#native-pending-btn")).unwrap();
            assert_eq!(node.attr("aria-busy".into()), Some("true"));
            assert_eq!(node.attr("aria-disabled".into()), Some("true"));
            assert_eq!(node.attr("data-pending".into()), Some(""));
            assert_eq!(node.attr("disabled".into()), None);
        }

        // Focus remains on the pending <button> and duplicate clicks / Enter / Space are suppressed.
        focus_node(&mut harness, "#native-pending-btn");
        assert_native_focus_id(&harness, "#native-pending-btn");

        click_and_pump(&mut harness, "#native-pending-btn");
        assert_eq!(click_count.get(), 0, "pending button must suppress clicks");
        assert_eq!(
            press_count.get(),
            0,
            "pending button must suppress on_press"
        );

        focus_node(&mut harness, "#native-pending-btn");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
        send_key_and_pump(&mut harness, Key::Character(" ".to_string()), Code::Space);
        assert_eq!(
            click_count.get(),
            0,
            "pending button must suppress Enter/Space"
        );
        assert_eq!(
            press_count.get(),
            0,
            "pending button must suppress Enter/Space"
        );
        assert_native_focus_id(&harness, "#native-pending-btn");

        // Tab is NOT suppressed by pending state.
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
        assert!(
            tab_key_seen.get(),
            "Tab key must pass through pending button keydown handler"
        );

        // AsyncButtonAction in flight: first click launches action and sets pending attrs;
        // duplicate click while in flight is suppressed.
        click_and_pump(&mut harness, "#native-async-action-btn");
        assert_eq!(async_action_calls.get(), 1);
        {
            let base = harness.base();
            let node = base
                .get_node(harness.node("#native-async-action-btn"))
                .unwrap();
            assert_eq!(node.attr("aria-busy".into()), Some("true"));
            assert_eq!(node.attr("aria-disabled".into()), Some("true"));
            assert_eq!(node.attr("data-pending".into()), Some(""));
            assert_eq!(node.attr("disabled".into()), None);
        }
        click_and_pump(&mut harness, "#native-async-action-btn");
        assert_eq!(
            async_action_calls.get(),
            1,
            "duplicate click while AsyncButtonAction is in flight must be suppressed"
        );
    }

}
