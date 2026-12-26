#![allow(dead_code, unused_imports)]

use std::{cell::RefCell, rc::Rc};

#[cfg(feature = "native")]
use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent};
#[cfg(feature = "native")]
use crate::common::native_fixture::*;
use dioxus::prelude::*;
use monoxus_dom_menus::context_menu::MenuRootContext;

#[derive(Clone, Default, PartialEq)]
pub(super) struct ContextProbeSnapshot {
    pub(super) open: bool,
    pub(super) modal: bool,
    pub(super) trigger_id: String,
    pub(super) content_id: String,
}

#[component]
pub(super) fn ContextProbe(out: Rc<RefCell<ContextProbeSnapshot>>) -> Element {
    let root = use_context::<MenuRootContext>();
    *out.borrow_mut() = ContextProbeSnapshot {
        open: root.is_open(),
        modal: root.is_modal(),
        trigger_id: root.trigger_id.read().clone(),
        content_id: root.root_surface.current_content_id(),
    };
    rsx! {}
}


#[cfg(feature = "native")]
pub(super) fn make_pointer_event(
    id: BlitzPointerId,
    x: f32,
    y: f32,
    button: MouseEventButton,
    buttons: MouseEventButtons,
) -> BlitzPointerEvent {
    BlitzPointerEvent {
        id,
        is_primary: true,
        coords: PointerCoords {
            page_x: x,
            page_y: y,
            screen_x: x,
            screen_y: y,
            client_x: x,
            client_y: y,
        },
        button,
        buttons,
        mods: Default::default(),
        details: PointerDetails::default(),
        element: Default::default(),
        active_pointers: Default::default(),
    }
}

#[cfg(feature = "native")]
pub(super) fn right_click_at(
    harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    x: f32,
    y: f32,
) {
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(make_pointer_event(
        BlitzPointerId::MOUSE,
        x,
        y,
        MouseEventButton::Secondary,
        MouseEventButtons::Secondary,
    ))));
    drain_polls_and_resolve(harness);
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(make_pointer_event(
        BlitzPointerId::MOUSE,
        x,
        y,
        MouseEventButton::Secondary,
        MouseEventButtons::empty(),
    ))));
    drain_polls_and_resolve(harness);
    advance_frame_and_pump(harness, 0.02);
    advance_frame_and_pump(harness, 0.02);
    drain_polls_and_resolve(harness);
}
