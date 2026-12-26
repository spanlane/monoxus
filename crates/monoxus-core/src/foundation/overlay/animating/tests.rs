use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::foundation::overlay::floating::Size;

use super::{
    PopupViewportRenderState, format_px_value, use_popup_auto_resize_with_host,
    use_popup_viewport_with_host,
};
use crate::host::{
    ClockHost, HostGuard, HostHandle, HostSubtreeSnapshot, NOOP_HOST, OverlayAnimatingHost,
    next_host_lane_id,
};

struct DefaultAnimatingHost;
impl OverlayAnimatingHost for DefaultAnimatingHost {}

#[test]
fn format_px_value_rounds_up_at_two_decimals_and_preserves_exact_integers() {
    assert_eq!(format_px_value(378.001), "378.01px");
    assert_eq!(format_px_value(378.004), "378.01px");
    assert_eq!(format_px_value(378.0), "378px");
}

#[test]
fn overlay_animating_host_default_impl_compiles_and_is_noop() {
    static DEFAULT_HOST: DefaultAnimatingHost = DefaultAnimatingHost;
    let host = HostHandle::new(
        next_host_lane_id(),
        NOOP_HOST.focus(),
        NOOP_HOST.clock(),
        NOOP_HOST.announce(),
    )
    .with_overlay_animating(&DEFAULT_HOST);

    let anim = host.overlay_animating();
    assert_eq!(anim.element_offset_size("el"), None);
    anim.set_style_property("el", "--popup-width", "120px");
    anim.remove_style_property("el", "--popup-width");
    assert!(anim.watch_animations_finish("el", Rc::new(|| {})).is_none());
    assert_eq!(
        anim.measure_popup_unconstrained("p", Some("pos"), Some("prev"), Some("cur")),
        None
    );
    assert!(anim.capture_children_snapshot("cur").is_none());
    let snap = HostSubtreeSnapshot::new(42_u32);
    assert!(!anim.mount_children_snapshot("prev", &snap));
    anim.clear_children_snapshot("prev");
}

#[derive(Default)]
struct MockAnimatingState {
    next_frame_cbs: RefCell<Vec<Rc<dyn Fn()>>>,
    active_frame_guards: Cell<usize>,
    active_anim_guards: Cell<usize>,
    anim_finish_cbs: RefCell<Vec<Rc<dyn Fn()>>>,
    mounted_snapshots: RefCell<Vec<String>>,
    cleared_targets: RefCell<Vec<String>>,
    measured_size: Cell<Size>,
}

struct DropCounter(Rc<MockAnimatingState>, bool);
impl Drop for DropCounter {
    fn drop(&mut self) {
        if self.1 {
            self.0
                .active_anim_guards
                .set(self.0.active_anim_guards.get().saturating_sub(1));
        } else {
            self.0
                .active_frame_guards
                .set(self.0.active_frame_guards.get().saturating_sub(1));
        }
    }
}

struct MockHost {
    state: Rc<MockAnimatingState>,
}

impl ClockHost for MockHost {
    fn now_ms(&self) -> Option<u64> {
        Some(100)
    }
    fn local_today_ymd(&self) -> (i32, u8, u8) {
        (2026, 12, 22)
    }
    fn set_timeout(&self, _delay_ms: u64, _on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }
    fn schedule_next_frame(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        self.state.next_frame_cbs.borrow_mut().push(on_fire);
        self.state
            .active_frame_guards
            .set(self.state.active_frame_guards.get() + 1);
        Some(HostGuard::new(DropCounter(Rc::clone(&self.state), false)))
    }
}

impl OverlayAnimatingHost for MockHost {
    fn element_offset_size(&self, _id: &str) -> Option<Size> {
        Some(self.state.measured_size.get())
    }

    fn watch_animations_finish(
        &self,
        _id: &str,
        on_finish: Rc<dyn Fn()>,
    ) -> Option<HostGuard> {
        self.state.anim_finish_cbs.borrow_mut().push(on_finish);
        self.state
            .active_anim_guards
            .set(self.state.active_anim_guards.get() + 1);
        Some(HostGuard::new(DropCounter(Rc::clone(&self.state), true)))
    }

    fn measure_popup_unconstrained(
        &self,
        _popup_id: &str,
        _positioner_id: Option<&str>,
        _previous_id: Option<&str>,
        _current_id: Option<&str>,
    ) -> Option<Size> {
        Some(self.state.measured_size.get())
    }

    fn capture_children_snapshot(&self, source_id: &str) -> Option<HostSubtreeSnapshot> {
        Some(HostSubtreeSnapshot::new(source_id.to_owned()))
    }

    fn mount_children_snapshot(
        &self,
        target_id: &str,
        _snapshot: &HostSubtreeSnapshot,
    ) -> bool {
        self.state
            .mounted_snapshots
            .borrow_mut()
            .push(target_id.to_owned());
        true
    }

    fn clear_children_snapshot(&self, target_id: &str) {
        self.state
            .cleared_targets
            .borrow_mut()
            .push(target_id.to_owned());
    }
}

#[test]
fn popup_viewport_cleans_up_snapshot_and_guards_on_rapid_switch_and_unmount() {
    let state = Rc::new(MockAnimatingState {
        measured_size: Cell::new(Size::new(200.0, 120.0)),
        ..Default::default()
    });
    let mock: &'static MockHost = Box::leak(Box::new(MockHost {
        state: Rc::clone(&state),
    }));
    let host = HostHandle::new(
        next_host_lane_id(),
        NOOP_HOST.focus(),
        mock,
        NOOP_HOST.announce(),
    )
    .with_overlay_animating(mock);

    #[derive(Props, Clone, PartialEq)]
    struct HarnessProps {
        host: HostHandle,
        mounted_slot: Rc<RefCell<Option<Signal<bool>>>>,
        key_slot: Rc<RefCell<Option<Signal<String>>>>,
        latest: Rc<RefCell<Option<PopupViewportRenderState>>>,
        latest_size_vars: Rc<RefCell<Option<String>>>,
    }

    #[component]
    fn Child(
        host: HostHandle,
        content_key: String,
        latest: Rc<RefCell<Option<PopupViewportRenderState>>>,
        latest_size_vars: Rc<RefCell<Option<String>>>,
    ) -> Element {
        let vp = use_popup_viewport_with_host(
            host,
            "vp-test",
            true,
            true,
            content_key.clone(),
            None,
        );
        let resize = use_popup_auto_resize_with_host(
            host,
            true,
            true,
            content_key,
            "popup-test".into(),
            Some("pos-test".into()),
            Some(vp.previous_id.clone()),
            Some(vp.current_id.clone()),
            None,
        );
        *latest.borrow_mut() = Some(vp);
        *latest_size_vars.borrow_mut() = resize.size_vars();
        rsx! { div {} }
    }

    #[component]
    fn Harness(props: HarnessProps) -> Element {
        let mounted = use_signal(|| true);
        let content_key = use_signal(|| "t1".to_owned());
        *props.mounted_slot.borrow_mut() = Some(mounted);
        *props.key_slot.borrow_mut() = Some(content_key);
        if !mounted() {
            return rsx! {};
        }
        rsx! {
            Child {
                host: props.host,
                content_key: content_key(),
                latest: props.latest,
                latest_size_vars: props.latest_size_vars,
            }
        }
    }

    let mounted_slot = Rc::new(RefCell::new(None));
    let key_slot = Rc::new(RefCell::new(None));
    let latest = Rc::new(RefCell::new(None));
    let latest_size_vars = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        Harness,
        HarnessProps {
            host,
            mounted_slot: Rc::clone(&mounted_slot),
            key_slot: Rc::clone(&key_slot),
            latest: Rc::clone(&latest),
            latest_size_vars: Rc::clone(&latest_size_vars),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(!latest.borrow().as_ref().unwrap().is_transitioning);
    assert!(state.cleared_targets.borrow().is_empty());

    // Switch 1: t1 -> t2 starts transitioning, mounts snapshot, schedules frame guard.
    state.measured_size.set(Size::new(260.0, 150.0));
    dom.in_scope(ScopeId::APP, || {
        key_slot.borrow().unwrap().set("t2".to_owned());
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(latest.borrow().as_ref().unwrap().is_transitioning);
    assert_eq!(
        latest_size_vars.borrow().as_deref(),
        Some("--popup-width: 200px; --popup-height: 120px;")
    );
    assert_eq!(
        state.mounted_snapshots.borrow().as_slice(),
        ["vp-test-previous"]
    );
    assert_eq!(
        state.cleared_targets.borrow().as_slice(),
        ["vp-test-previous"]
    );
    assert!(state.active_frame_guards.get() >= 1);

    // Rapid Switch 2 mid-flight: t2 -> t3 clears previous snapshot and drops prior guards.
    state.measured_size.set(Size::new(300.0, 180.0));
    dom.in_scope(ScopeId::APP, || {
        key_slot.borrow().unwrap().set("t3".to_owned());
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(latest.borrow().as_ref().unwrap().is_transitioning);
    assert_eq!(state.cleared_targets.borrow().len(), 2);
    assert_eq!(state.mounted_snapshots.borrow().len(), 2);

    // Unmount drops all active frame/animation guards and clears `[data-previous]`.
    dom.in_scope(ScopeId::APP, || {
        mounted_slot.borrow().unwrap().set(false);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(state.active_frame_guards.get(), 0);
    assert_eq!(state.active_anim_guards.get(), 0);
    assert_eq!(state.cleared_targets.borrow().len(), 3);
    assert_eq!(
        state.cleared_targets.borrow().last().map(String::as_str),
        Some("vp-test-previous")
    );
}
