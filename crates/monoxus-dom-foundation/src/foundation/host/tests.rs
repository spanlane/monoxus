use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;

use super::overlay_state::{extract_inline_style_property, inline_fill_mode_holds_end};
use super::{ClockHost, DOM_HOST, DOM_HOST_ADAPTER, DOM_LANE_ID, dom_host};

#[test]
fn dom_host_exposes_lane_id_clock_and_scroll_without_runtime() {
    assert_eq!(DOM_HOST.lane_id(), DOM_LANE_ID);
    assert_eq!(dom_host(), DOM_HOST);
    assert!(DOM_HOST_ADAPTER.now_ms().is_some());
    let (year, month, day) = DOM_HOST_ADAPTER.local_today_ymd();
    assert!(year >= 1970);
    assert!((1..=12).contains(&month));
    assert!((1..=31).contains(&day));
    assert!(
        DOM_HOST_ADAPTER
            .set_timeout(10, Rc::new(|| {}))
            .is_none()
    );

    // ScrollHost and FocusHost::blur_by_id safely no-op without an active document.
    DOM_HOST.focus().blur_by_id("missing");
    assert_eq!(DOM_HOST.scroll().viewport_scroll_metrics("missing"), None);
    assert_eq!(DOM_HOST.scroll().node_box_padding_and_gap("missing"), None);
    assert!(!DOM_HOST.scroll().scroll_to("missing", 0.0, 40.0, false));
    assert!(!DOM_HOST.scroll().prefers_reduced_motion());
}

#[test]
fn fm_a1_dom_clock_host_timer_guard_cancels_task_on_drop() {
    let fired = Rc::new(Cell::new(0usize));
    let guard_slot: Rc<RefCell<Option<super::HostTimerGuard>>> = Rc::new(RefCell::new(None));

    let fired_probe = Rc::clone(&fired);
    let slot_probe = Rc::clone(&guard_slot);
    let mut dom = VirtualDom::new_with_props(
        move |()| {
            let f = Rc::clone(&fired_probe);
            let slot = Rc::clone(&slot_probe);
            use_hook(move || {
                let guard = DOM_HOST_ADAPTER.set_timeout(1, Rc::new(move || f.set(f.get() + 1)));
                *slot.borrow_mut() = guard;
            });
            rsx! { div {} }
        },
        (),
    );
    dom.rebuild_in_place();
    assert!(guard_slot.borrow().is_some());

    // Drop guard immediately before the timer fires -> armed=false + Task::cancel().
    drop(guard_slot.borrow_mut().take());
    std::thread::sleep(std::time::Duration::from_millis(15));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(fired.get(), 0);
}

#[test]
fn extract_inline_style_property_edge_cases() {
    assert_eq!(
        extract_inline_style_property("", "animation-fill-mode"),
        None
    );
    assert_eq!(
        extract_inline_style_property("opacity: 1; color: red", "animation-fill-mode"),
        None
    );
    assert_eq!(
        extract_inline_style_property(
            "  Animation-Fill-Mode :  both ; color: red ",
            "animation-fill-mode"
        ),
        Some("both".to_owned())
    );
    assert_eq!(
        extract_inline_style_property(
            "animation-fill-mode: none; animation-fill-mode: backwards",
            "animation-fill-mode"
        ),
        Some("backwards".to_owned())
    );
    assert_eq!(
        extract_inline_style_property(
            "animation-fill-mode: forwards; animation-fill-mode:   ;",
            "animation-fill-mode"
        ),
        Some("forwards".to_owned())
    );
    assert_eq!(
        extract_inline_style_property(
            "malformed-entry; animation-fill-mode: forwards; trailing",
            "animation-fill-mode"
        ),
        Some("forwards".to_owned())
    );
}

#[test]
fn inline_fill_mode_holds_end_detects_forwards_and_both() {
    assert!(!inline_fill_mode_holds_end(""));
    assert!(!inline_fill_mode_holds_end("opacity: 1;"));
    assert!(!inline_fill_mode_holds_end("animation-fill-mode: none;"));
    assert!(!inline_fill_mode_holds_end(
        "animation-fill-mode: backwards;"
    ));
    assert!(inline_fill_mode_holds_end("animation-fill-mode: forwards;"));
    assert!(inline_fill_mode_holds_end("animation-fill-mode: BOTH;"));
    assert!(inline_fill_mode_holds_end(
        "animation-fill-mode: forwards, both;"
    ));
    assert!(!inline_fill_mode_holds_end(
        "animation-fill-mode: forwards, none;"
    ));
    assert!(inline_fill_mode_holds_end(
        "animation: exit 200ms 50ms both;"
    ));
    assert!(inline_fill_mode_holds_end(
        "animation: fade 150ms forwards, slide 150ms both;"
    ));
    assert!(!inline_fill_mode_holds_end(
        "animation: fade 150ms forwards, slide 150ms linear;"
    ));
}

#[test]
fn enter_frame_count_matches_host_target() {
    use super::OverlayPresenceHost;

    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
    {
        assert_eq!(DOM_HOST_ADAPTER.enter_frame_count(), 1);
        assert_eq!(DOM_HOST_ADAPTER.deferred_ending_frame_count(), 1);
    }
    #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
    {
        assert_eq!(DOM_HOST_ADAPTER.enter_frame_count(), 2);
        assert_eq!(DOM_HOST_ADAPTER.deferred_ending_frame_count(), 2);
    }
}
