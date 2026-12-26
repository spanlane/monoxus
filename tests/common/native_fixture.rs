//! Headless Native Test Fixture for Dioxus / Blitz Native testing.
//!
//! Provides thin, ergonomic harness orchestration and assertions around
//! `blitz-test-harness` for testing headless Dioxus components without window or GPU overhead.

#![allow(dead_code)]

use blitz_dom::Document;
use blitz_test_harness::Harness;
use blitz_traits::SmolStr;
use blitz_traits::events::{
    BlitzKeyEvent, BlitzPointerEvent, BlitzPointerId, KeyState, MouseEventButton,
    MouseEventButtons, PointerCoords, PointerDetails, UiEvent, UiEventData,
};
use dioxus::prelude::Element;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, Location, Modifiers};

pub static NATIVE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn mount_native_vdom(vdom: dioxus::prelude::VirtualDom) -> Harness<DioxusDocument> {
    let opts = blitz_test_harness::HarnessOptions::default();
    let mut doc = DioxusDocument::new(
        vdom,
        blitz_dom::DocumentConfig {
            viewport: Some(blitz_traits::shell::Viewport::new(
                opts.width,
                opts.height,
                opts.scale,
                opts.color_scheme,
            )),
            base_url: opts.base_url,
            net_provider: opts.net_provider,
            ..Default::default()
        },
    );
    let native_doc = oxidase::dom::Document::from_base(doc.inner.clone());
    native_doc.attach_engine_bridges();
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    let doc_for_vdom = native_doc;
    doc.vdom.in_scope(dioxus::core::ScopeId::ROOT, move || {
        dioxus::prelude::provide_context(doc_for_vdom);
    });
    doc.initial_build();
    let mut harness = Harness::wrap(doc);
    drain_polls_and_resolve(&mut harness);
    harness
}

/// Mounts a Dioxus scenario component headlessly into a Blitz document harness.
///
/// Attaches oxidase bridges and provides the native document context before `initial_build()`,
/// then drains pending VirtualDom polls and resolves initial style/layout.
pub fn mount_native_scenario(app: fn() -> Element) -> Harness<DioxusDocument> {
    mount_native_vdom(dioxus::prelude::VirtualDom::new(app))
}

/// Mounts a Dioxus scenario component with explicit props headlessly into a Blitz document harness.
pub fn mount_native_scenario_with_props<P>(
    app: fn(P) -> Element,
    props: P,
) -> Harness<DioxusDocument>
where
    P: Clone + 'static,
{
    mount_native_vdom(dioxus::prelude::VirtualDom::new_with_props(app, props))
}

/// Drains up to 4 pending VirtualDom poll cycles and resolves style/layout at the harness time.
pub fn drain_polls_and_resolve<D: Document>(harness: &mut Harness<D>) {
    for _ in 0..4 {
        if !harness.doc.poll(None) {
            break;
        }
    }
    let time = harness.time();
    let mut doc = harness.doc.inner_mut();
    let ts = (doc.time_origin() + std::time::Duration::from_secs_f64(time.max(0.0)))
        .max(doc.frame_time());
    doc.resolve_frame(ts);
}

/// Advances simulated animation clock by `dt_seconds`, resolves native animation/transition
/// events through the unified pending queue, ticks the oxidase frame, and pumps layout.
pub fn advance_frame_and_pump(harness: &mut Harness<DioxusDocument>, dt_seconds: f64) {
    let native_doc = oxidase::dom::Document::from_base(harness.doc.inner.clone());
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    let next_time = harness.time() + dt_seconds;
    native_doc.resolve(next_time);
    harness.tick(dt_seconds);
    oxidase::frame::tick(std::time::Duration::from_secs_f64(dt_seconds));
    harness.pump();
}

/// Interaction Helper: Clicks the node matching `selector`, drains polls/resolves, ticks frame, and pumps.
pub fn click_and_pump<D: Document>(harness: &mut Harness<D>, selector: &str) {
    let (x, y) = harness.center_of(selector);
    click_at_and_pump(harness, x, y);
}

/// Interaction Helper: Clicks the node matching `selector` and drains VDOM polls/layout without
/// ticking the rAF frame clock, preserving Frame-0 `data-starting-style` prior to the enter tick.
pub fn click_without_frame_tick<D: Document>(harness: &mut Harness<D>, selector: &str) {
    let (x, y) = harness.center_of(selector);
    let event = blitz_test_harness::mouse_pointer_event(x, y);
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(event.clone()),
    ));
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerUp(event),
    ));
    drain_polls_and_resolve(harness);
}

/// Interaction Helper: Clicks at page coordinates `(x, y)`, dispatching capture event and then pumping layout.
pub fn click_at_and_pump<D: Document>(harness: &mut Harness<D>, x: f32, y: f32) {
    let event = blitz_test_harness::mouse_pointer_event(x, y);
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(event.clone())));
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(event)));
    drain_polls_and_resolve(harness);
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    drain_polls_and_resolve(harness);
    harness.tick(0.01);
}

/// Interaction Helper: Sends a keydown followed by keyup for the given `key` and `code`, then runs `pump()`.
pub fn send_key_and_pump<D: Document>(harness: &mut Harness<D>, key: Key, code: Code) {
    send_key_and_pump_with(harness, key, code, Modifiers::default());
}

/// Interaction Helper: Sends keydown and keyup with explicit `modifiers`, then runs `pump()` and `tick(0.01)`.
pub fn send_key_and_pump_with<D: Document>(
    harness: &mut Harness<D>,
    key: Key,
    code: Code,
    modifiers: Modifiers,
) {
    let text = match (&key, KeyState::Pressed) {
        (Key::Character(t), KeyState::Pressed) => Some(SmolStr::new(t)),
        _ => None,
    };

    let down_event = BlitzKeyEvent {
        key: key.clone(),
        code,
        modifiers,
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state: KeyState::Pressed,
        text,
    };

    let up_event = BlitzKeyEvent {
        key,
        code,
        modifiers,
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state: KeyState::Released,
        text: None,
    };

    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(down_event)));
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up_event)));
    drain_polls_and_resolve(harness);
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    drain_polls_and_resolve(harness);
    harness.tick(0.01);
}

/// Interaction Helper: Scrolls with the mouse wheel at page coordinates `(x, y)` by `(delta_x, delta_y)`,
/// ticks the frame clock for 16ms to execute coalesced trailing frame callbacks, and pumps layout.
pub fn wheel_at_and_pump<D: Document>(
    harness: &mut Harness<D>,
    x: f32,
    y: f32,
    delta_x: f64,
    delta_y: f64,
) {
    harness.wheel_at(x, y, delta_x, delta_y);
    harness.pump();
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    harness.pump();
    harness.tick(0.01);
}

/// Sets native focus to the element matching `selector` and pumps the harness.
pub fn focus_node<D: Document>(harness: &mut Harness<D>, selector: &str) {
    let node_id = harness.node(selector);
    harness.base_mut().set_focus_to(node_id);
    harness.pump();
}

/// Focus Assertion Helper: Verifies that `harness.base().active_focus_node_id()`
/// (or `harness.focused()`) matches the DOM node for `expected_id`.
pub fn assert_native_focus_id<D: Document>(harness: &Harness<D>, expected_id: &str) {
    let raw_id = expected_id.trim_start_matches('#');
    let attr_sel = format!("[id=\"{raw_id}\"]");

    let expected_node_id = harness
        .base()
        .get_element_by_id(raw_id)
        .or_else(|| harness.query(&attr_sel))
        .unwrap_or_else(|| panic!("No node found in document matching id '{raw_id}'"));

    let active_node_id = harness
        .base()
        .active_focus_node_id()
        .or_else(|| harness.focused())
        .unwrap_or_else(|| {
            panic!("Expected active focused node for '{expected_id}', but no node was focused")
        });

    assert_eq!(
        active_node_id, expected_node_id,
        "Active focus node {active_node_id:?} does not match expected node {expected_node_id:?} for '#{raw_id}'"
    );

    let doc = harness.base();
    let node = doc
        .get_node(active_node_id)
        .expect("Active focus node not found in document");
    let node_id_attr = node.attr(blitz_dom::local_name!("id"));
    assert_eq!(
        node_id_attr,
        Some(raw_id),
        "Active focused element has id attribute {node_id_attr:?}, expected '{raw_id}'"
    );
}

/// Focus Modality Helper: Verifies active focus ownership on `expected_id` AND its live
/// `:focus-visible` selector state in `BaseDocument`.
pub fn assert_native_focus_visible<D: Document>(
    harness: &Harness<D>,
    expected_id: &str,
    expected_focus_visible: bool,
) {
    assert_native_focus_id(harness, expected_id);
    let raw_id = expected_id.trim_start_matches('#');
    let attr_sel = format!("[id=\"{raw_id}\"]");
    let node_id = harness
        .base()
        .get_element_by_id(raw_id)
        .unwrap_or_else(|| harness.node(&attr_sel));
    let actual = harness.base().is_focus_visible(node_id);
    assert_eq!(
        actual, expected_focus_visible,
        "Expected '#{raw_id}' :focus-visible={expected_focus_visible}, got {actual}"
    );
}

/// Relational Geometry Helper: Asserts that `content_sel` is vertically positioned below
/// `trigger_sel` within the given tolerance.
///
/// Verifies: `content_rect.y >= (trigger_rect.y + trigger_rect.height) - tolerance`.
pub fn assert_relative_below<D: Document>(
    harness: &Harness<D>,
    trigger_sel: &str,
    content_sel: &str,
    tolerance: f32,
) {
    let trigger_rect = harness.layout_rect(trigger_sel);
    let content_rect = harness.layout_rect(content_sel);
    let trigger_bottom = trigger_rect.y + trigger_rect.height;

    assert!(
        content_rect.y >= trigger_bottom - tolerance,
        "Expected '{content_sel}' (y={}) to be below '{trigger_sel}' (bottom={trigger_bottom}) with tolerance {tolerance}",
        content_rect.y
    );
}

/// Relational Geometry Helper: Asserts that `content_sel` is horizontally aligned with
/// `trigger_sel` within the given tolerance (checking left-edge or center-point alignment).
#[allow(dead_code)]
pub fn assert_relative_aligned<D: Document>(
    harness: &Harness<D>,
    trigger_sel: &str,
    content_sel: &str,
    tolerance: f32,
) {
    let trigger_rect = harness.layout_rect(trigger_sel);
    let content_rect = harness.layout_rect(content_sel);

    let left_diff = (content_rect.x - trigger_rect.x).abs();
    let center_diff = (content_rect.center().0 - trigger_rect.center().0).abs();

    assert!(
        left_diff <= tolerance || center_diff <= tolerance,
        "Expected '{content_sel}' to align horizontally with '{trigger_sel}' within tolerance {tolerance}. Left diff: {left_diff}, Center diff: {center_diff}",
    );
}

/// Relational Geometry Helper: Asserts that `content_sel` is vertically positioned above
/// `trigger_sel` within the given tolerance.
///
/// Verifies: `content_rect.y + content_rect.height <= trigger_rect.y + tolerance`.
pub fn assert_relative_above<D: Document>(
    harness: &Harness<D>,
    trigger_sel: &str,
    content_sel: &str,
    tolerance: f32,
) {
    let trigger_rect = harness.layout_rect(trigger_sel);
    let content_rect = harness.layout_rect(content_sel);
    let content_bottom = content_rect.y + content_rect.height;

    assert!(
        content_bottom <= trigger_rect.y + tolerance,
        "Expected '{content_sel}' (bottom={content_bottom}) to be above '{trigger_sel}' (y={}) with tolerance {tolerance}",
        trigger_rect.y
    );
}

/// Relational Geometry Helper: Asserts that the element matching `selector` has non-empty width and height.
pub fn assert_rect_non_empty<D: Document>(harness: &Harness<D>, selector: &str) {
    let rect = harness.layout_rect(selector);
    assert!(
        rect.width > 0.0 && rect.height > 0.0,
        "Expected non-empty rect for '{selector}', but got width={}, height={}",
        rect.width,
        rect.height
    );
}

/// Reads the current `(scroll_left, scroll_top)` offset of the element matching `selector`.
pub fn scroll_offset<D: Document>(harness: &Harness<D>, selector: &str) -> (f64, f64) {
    let node_id = harness.node(selector);
    let base = harness.base();
    let offset = base
        .get_node(node_id)
        .unwrap_or_else(|| panic!("No node found for scroll_offset selector '{selector}'"))
        .scroll_offset();
    (offset.x, offset.y)
}

/// Mutates the `(scroll_left, scroll_top)` offset of the element matching `selector` and resolves layout.
pub fn set_scroll_offset<D: Document>(harness: &mut Harness<D>, selector: &str, x: f64, y: f64) {
    let node_id = harness.node(selector);
    {
        let mut doc = harness.base_mut();
        let node = doc
            .get_node_mut(node_id)
            .unwrap_or_else(|| panic!("No node found for set_scroll_offset selector '{selector}'"));
        let offset = node.scroll_offset_mut();
        offset.x = x;
        offset.y = y;
    }
    drain_polls_and_resolve(harness);
}

/// Interaction Helper: Moves the pointer over the center of `selector` and drains polls without
/// ticking the rAF clock, preserving Frame-0 `data-starting-style` for hover overlays.
pub fn hover_without_frame_tick<D: Document>(harness: &mut Harness<D>, selector: &str) {
    let (x, y) = harness.center_of(selector);
    harness.move_mouse_to(x, y);
    drain_polls_and_resolve(harness);
}

/// Interaction Helper: Moves the pointer over the center of `selector`, drains polls, ticks frame, and pumps.
pub fn hover_and_pump<D: Document>(harness: &mut Harness<D>, selector: &str) {
    let (x, y) = harness.center_of(selector);
    harness.move_mouse_to(x, y);
    drain_polls_and_resolve(harness);
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    drain_polls_and_resolve(harness);
    harness.tick(0.01);
}

fn make_secondary_pointer_event(
    x: f32,
    y: f32,
    buttons: MouseEventButtons,
) -> BlitzPointerEvent {
    BlitzPointerEvent {
        id: BlitzPointerId::MOUSE,
        is_primary: true,
        coords: PointerCoords {
            page_x: x,
            page_y: y,
            screen_x: x,
            screen_y: y,
            client_x: x,
            client_y: y,
        },
        button: MouseEventButton::Secondary,
        buttons,
        mods: Default::default(),
        details: PointerDetails::default(),
        element: Default::default(),
        active_pointers: Default::default(),
    }
}

/// Interaction Helper: Dispatches a secondary-button (right) click at the center of `selector` and pumps.
pub fn right_click_and_pump<D: Document>(harness: &mut Harness<D>, selector: &str) {
    let (x, y) = harness.center_of(selector);
    right_click_at_and_pump(harness, x, y);
}

/// Interaction Helper: Dispatches a secondary-button (right) click at page coordinates `(x, y)` and pumps.
pub fn right_click_at_and_pump<D: Document>(harness: &mut Harness<D>, x: f32, y: f32) {
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(
        make_secondary_pointer_event(x, y, MouseEventButtons::Secondary),
    )));
    drain_polls_and_resolve(harness);
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(
        make_secondary_pointer_event(x, y, MouseEventButtons::empty()),
    )));
    drain_polls_and_resolve(harness);
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    drain_polls_and_resolve(harness);
    harness.tick(0.01);
}

/// Asserts that `item_sel` lies fully inside `container_sel`'s vertical viewport inset by
/// symmetric `scroll_padding_y` (scaled by any active CSS `scale` transform on `container_sel`).
pub fn assert_item_visible_with_scroll_padding<D: Document>(
    harness: &Harness<D>,
    container_sel: &str,
    item_sel: &str,
    scroll_padding_y: f32,
    tolerance: f32,
) {
    let container_node = harness.node(container_sel);
    let container_rect = harness.layout_rect_of(container_node);
    let item_rect = harness.layout_rect(item_sel);
    let (unscaled_h, scroll_y, max_scroll_y) = {
        let base = harness.base();
        let node = base
            .get_node(container_node)
            .unwrap_or_else(|| panic!("No node found for container selector '{container_sel}'"));
        let layout = node.final_layout();
        let sy = node.scroll_offset().y as f32;
        let max_sy = (layout.scrollable_overflow_rect.bottom() - layout.size.height).max(0.0);
        (layout.size.height, sy, max_sy)
    };
    let scale_y = if unscaled_h.is_finite() && unscaled_h > 1e-4 {
        container_rect.height / unscaled_h
    } else {
        1.0
    };
    let effective_pad = scroll_padding_y * scale_y;
    let pad_top = if scroll_y <= 0.5 { 0.0 } else { effective_pad };
    let pad_bottom = if max_scroll_y > 0.0 && scroll_y >= max_scroll_y - 0.5 {
        0.0
    } else {
        effective_pad
    };
    let padded_top = container_rect.y + pad_top;
    let padded_bottom = container_rect.y + container_rect.height - pad_bottom;

    assert!(
        item_rect.y >= padded_top - tolerance
            && item_rect.y + item_rect.height <= padded_bottom + tolerance,
        "Item '{item_sel}' rect {item_rect:?} must lie inside '{container_sel}' padded viewport [{padded_top}..{padded_bottom}] (container={container_rect:?}, scroll_padding_y={scroll_padding_y}, scale_y={scale_y}, tolerance={tolerance})"
    );
}

/// Asserts that `content_sel` is mounted inside a `[data-portal-host="default"]` node
/// reparented under `#main`, returning the portal host `NodeId`.
pub fn assert_portal_in_main<D: Document>(
    harness: &Harness<D>,
    content_sel: &str,
) -> blitz_dom::NodeId {
    let content_node = harness.node(content_sel);
    let doc = harness.base();
    let main_id = doc
        .get_element_by_id("main")
        .or_else(|| harness.query("#main"))
        .expect("Document must contain #main portal host container");

    let mut cur = Some(content_node);
    let mut portal_host = None;
    let mut reached_main = false;
    while let Some(nid) = cur {
        if nid == main_id {
            reached_main = true;
            break;
        }
        if portal_host.is_none()
            && let Some(el) = doc.get_node(nid).and_then(|n| n.element_data())
            && el
                .attrs()
                .iter()
                .any(|a| &*a.name.local == "data-portal-host" && a.value == "default")
        {
            portal_host = Some(nid);
        }
        cur = doc.get_node(nid).and_then(|n| n.parent);
    }

    let host_id = portal_host.unwrap_or_else(|| {
        panic!("Expected '{content_sel}' to be inside a [data-portal-host=\"default\"] ancestor")
    });
    assert!(
        reached_main,
        "Expected portal host {host_id:?} for '{content_sel}' to be reparented under #main ({main_id:?})"
    );
    host_id
}

/// Verifies Frame-0 `data-starting-style=""` + `data-state="open"`, 1-rAF enter clear,
/// CSS exit `data-ending-style=""` + `data-state="closed"`, and settled unmount.
pub fn assert_1raf_enter_and_settled_exit(
    harness: &mut Harness<DioxusDocument>,
    popup_sel: &str,
    open_without_tick: impl FnOnce(&mut Harness<DioxusDocument>),
    close_without_settle: impl FnOnce(&mut Harness<DioxusDocument>),
    exit_settle_secs: f64,
) {
    open_without_tick(harness);
    assert!(
        harness.query(popup_sel).is_some(),
        "Popup '{popup_sel}' must mount on Frame 0"
    );
    assert_eq!(
        harness.attr(popup_sel, "data-state").as_deref(),
        Some("open"),
        "Popup '{popup_sel}' must have data-state=\"open\" on Frame 0"
    );
    assert_eq!(
        harness.attr(popup_sel, "data-starting-style").as_deref(),
        Some(""),
        "Popup '{popup_sel}' must expose data-starting-style=\"\" on Frame 0"
    );

    advance_frame_and_pump(harness, 0.02);
    drain_polls_and_resolve(harness);
    assert_eq!(
        harness.attr(popup_sel, "data-starting-style").as_deref(),
        None,
        "Popup '{popup_sel}' must clear data-starting-style after 1 rAF"
    );
    assert_eq!(
        harness.attr(popup_sel, "data-state").as_deref(),
        Some("open"),
        "Popup '{popup_sel}' must remain data-state=\"open\" after enter rAF"
    );

    close_without_settle(harness);
    assert!(
        harness.query(popup_sel).is_some(),
        "Popup '{popup_sel}' must stay mounted during CSS exit animation"
    );
    assert_eq!(
        harness.attr(popup_sel, "data-state").as_deref(),
        Some("closed"),
        "Popup '{popup_sel}' must switch to data-state=\"closed\" during exit"
    );
    assert_eq!(
        harness.attr(popup_sel, "data-ending-style").as_deref(),
        Some(""),
        "Popup '{popup_sel}' must expose data-ending-style=\"\" during exit animation"
    );

    advance_frame_and_pump(harness, exit_settle_secs);
    drain_polls_and_resolve(harness);
    advance_frame_and_pump(harness, 0.02);
    drain_polls_and_resolve(harness);
    assert!(
        harness.query(popup_sel).is_none(),
        "Popup '{popup_sel}' must unmount after exit animation settles ({exit_settle_secs}s)"
    );
}
