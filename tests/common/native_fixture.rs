//! Headless Native Test Fixture for Dioxus / Blitz Native testing.
//!
//! Provides thin, ergonomic harness orchestration and assertions around
//! `blitz-test-harness` for testing headless Dioxus components without window or GPU overhead.

#![allow(dead_code)]

use blitz_dom::Document;
use blitz_test_harness::Harness;
use blitz_traits::SmolStr;
use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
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

/// Advances simulated animation clock by `dt_seconds`, flushes queued native animation and
/// transition events into the Dioxus VirtualDom, ticks the oxidase frame, and pumps layout.
pub fn advance_frame_and_pump(harness: &mut Harness<DioxusDocument>, dt_seconds: f64) {
    let native_doc = oxidase::dom::Document::from_base(harness.doc.inner.clone());
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    let next_time = harness.time() + dt_seconds;
    native_doc.resolve(next_time);
    harness.tick(dt_seconds);
    harness.doc.flush_animation_events();
    oxidase::frame::tick(std::time::Duration::from_secs_f64(dt_seconds));
    harness.pump();
}

/// Interaction Helper: Clicks the node matching `selector`, drains polls/resolves, ticks frame, and pumps.
pub fn click_and_pump<D: Document>(harness: &mut Harness<D>, selector: &str) {
    let (x, y) = harness.center_of(selector);
    click_at_and_pump(harness, x, y);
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
