#[cfg(feature = "native")]
use super::contracts_and_keyboard_test::{RangeSliderWithTicksScenario, SingleThumbSliderScenario};

use dioxus::prelude::*;
use monoxus::foundation::shared::{Direction, Orientation};
use monoxus_dom_forms::slider::*;


#[cfg(feature = "native")]
#[test]
fn slider_sibling_thumb_dom_structure_contract() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // Single-thumb scenario: Thumb is sibling of Track under Root, Range is inside Track.
    {
        let harness = mount_native_scenario(SingleThumbSliderScenario);
        let root_id = harness
            .query("#single-slider")
            .expect("SliderRoot must mount");
        let track_id = harness
            .query("[data-monoxus-slider-track]")
            .expect("SliderTrack must mount");
        let range_id = harness
            .query("[data-monoxus-slider-indicator]")
            .expect("SliderIndicator must mount");
        let thumb_id = harness
            .query("[data-monoxus-slider-thumb]")
            .expect("SliderThumb must mount");

        let base = harness.base();
        let root_children = &base.get_node(root_id).expect("root node").children;
        let track_children = &base.get_node(track_id).expect("track node").children;

        assert!(
            root_children.contains(&track_id),
            "SliderTrack must be a direct child of SliderRoot"
        );
        assert!(
            root_children.contains(&thumb_id),
            "SliderThumb must be a direct sibling of SliderTrack under SliderRoot"
        );
        assert!(
            !track_children.contains(&thumb_id),
            "SliderThumb must not be nested inside SliderTrack"
        );
        assert!(
            track_children.contains(&range_id),
            "SliderIndicator must remain inside SliderTrack"
        );
    }

    // Multi-thumb + ticks scenario: all thumbs, ticks, and labels are direct siblings of Track.
    {
        let harness = mount_native_scenario(RangeSliderWithTicksScenario);
        let root_id = harness
            .query("#range-slider")
            .expect("Range SliderRoot must mount");
        let track_id = harness
            .query("[data-monoxus-slider-track]")
            .expect("SliderTrack must mount");
        let range_id = harness
            .query("[data-monoxus-slider-indicator]")
            .expect("SliderIndicator must mount");
        let thumb_ids = harness.query_all("[data-monoxus-slider-thumb]");
        let tick_ids = harness.query_all("[data-monoxus-slider-mark]");
        let tick_label_ids = harness.query_all("[data-monoxus-slider-mark-label]");
        let thumb_label_ids = harness.query_all("[data-monoxus-slider-thumb-label]");

        assert_eq!(thumb_ids.len(), 2);
        assert_eq!(tick_ids.len(), 5);
        assert_eq!(tick_label_ids.len(), 3);
        assert_eq!(thumb_label_ids.len(), 2);

        let base = harness.base();
        let root_children = &base.get_node(root_id).expect("root node").children;
        let track_children = &base.get_node(track_id).expect("track node").children;

        assert!(track_children.contains(&range_id));
        for id in thumb_ids
            .into_iter()
            .chain(tick_ids)
            .chain(tick_label_ids)
            .chain(thumb_label_ids)
        {
            assert!(
                root_children.contains(&id),
                "Slider part {id} must be a direct child of SliderRoot"
            );
            assert!(
                !track_children.contains(&id),
                "Slider part {id} must not be nested inside SliderTrack"
            );
        }
    }
}

#[cfg(feature = "native")]
#[component]
fn ContainHorizontalSliderScenario() -> Element {
    rsx! {
        div {
            style: "width: 400px; padding: 20px;",
            SliderRoot {
                id: "contain-slider",
                default_value: SliderValue::Single(0.0),
                min: 0.0,
                max: 100.0,
                step: 1.0,
                thumb_alignment: monoxus::Slider::ThumbAlignment::Contain,
                style: "width: 300px; height: 24px; display: flex; align-items: center;",
                SliderTrack {
                    id: "contain-slider-track",
                    style: "width: 300px; height: 8px; position: relative;",
                    SliderIndicator {
                        id: "contain-slider-range",
                    }
                }
                SliderThumb {
                    id: "contain-slider-thumb",
                    index: 0,
                    aria_label: "Volume".to_string(),
                    style: "width: 20px; height: 20px; display: block;",
                }
            }
        }
    }
}

#[cfg(feature = "native")]
#[test]
fn slider_contain_post_mount_size_observation_contract() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, focus_node, mount_native_scenario, send_key_and_pump,
    };
    use keyboard_types::{Code, Key, NamedKey};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ContainHorizontalSliderScenario);
    harness.pump();

    let native_doc = oxidase::dom::Document::from_base(harness.doc.inner.clone());
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    native_doc.notify_layout_observers();
    harness.pump();

    let style_at_min = harness
        .attr("#contain-slider-thumb", "style")
        .expect("Contain slider thumb must have a style attribute at value=0");
    assert!(
        style_at_min.contains("left: 3.333"),
        "Contain thumb at value=0 must resolve inset left: 3.333...%, got: {style_at_min}"
    );
    assert!(
        !style_at_min.contains("left: 0%;"),
        "Contain thumb at value=0 must not remain at left: 0%, got: {style_at_min}"
    );

    focus_node(&mut harness, "#contain-slider-thumb");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);

    let style_at_max = harness
        .attr("#contain-slider-thumb", "style")
        .expect("Contain slider thumb must have a style attribute at value=100");
    assert!(
        style_at_max.contains("left: 96.666"),
        "Contain thumb at value=100 must resolve inset left: 96.666...%, got: {style_at_max}"
    );
    assert!(
        !style_at_max.contains("left: 100%;"),
        "Contain thumb at value=100 must not remain at left: 100%, got: {style_at_max}"
    );
}

#[test]
fn slider_controlled_rejection_keeps_aria_valuenow_and_nan_safety() {
    use std::cell::RefCell;
    use std::rc::Rc;

    type ObservedSliderAfterKey = Rc<RefCell<Option<(Vec<f64>, f64)>>>;

    #[component]
    fn ControlledProbe(
        proposed: Rc<RefCell<Vec<SliderValue>>>,
        observed_after_key: ObservedSliderAfterKey,
    ) -> Element {
        let mut rt = use_slider_context().0;
        let obs = observed_after_key.clone();
        use_hook(move || {
            rt.handle_keydown(0, "ArrowRight", false);
            let vals = rt.current_values();
            let valuenow = rt.thumb_attrs(0, None, None, None).aria_valuenow;
            *obs.borrow_mut() = Some((vals, valuenow));
        });
        let _ = proposed;
        rsx! {}
    }

    #[component]
    fn ControlledRejectionApp(
        proposed: Rc<RefCell<Vec<SliderValue>>>,
        observed_after_key: ObservedSliderAfterKey,
    ) -> Element {
        let proposed_cb = proposed.clone();
        rsx! {
            SliderRoot {
                id: "fm-col-1-controlled-slider",
                value: SliderValue::Single(25.0),
                min: 0.0,
                max: 100.0,
                step: 1.0,
                on_value_change: move |next: SliderValue| {
                    // Intentionally reject update (parent does not mutate `value`).
                    proposed_cb.borrow_mut().push(next);
                },
                SliderTrack {
                    SliderIndicator {}
                }
                SliderThumb { index: 0 }
                ControlledProbe {
                    proposed,
                    observed_after_key,
                }
            }
        }
    }

    let proposed = Rc::new(RefCell::new(Vec::new()));
    let observed = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        ControlledRejectionApp,
        ControlledRejectionAppProps {
            proposed: proposed.clone(),
            observed_after_key: observed.clone(),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert_eq!(*proposed.borrow(), vec![SliderValue::Single(26.0)]);
    let (vals, valuenow) = observed.borrow().clone().expect("probe ran");
    assert_eq!(
        vals,
        vec![25.0],
        "controlled rejection must keep internal values at 25.0"
    );
    assert_eq!(
        valuenow, 25.0,
        "controlled rejection must keep aria-valuenow at 25 with zero 1-frame flash"
    );

    // f64::NAN safety: must sanitize to `min` and re-render cleanly without infinite loop.
    #[component]
    fn NanProbe(out: Rc<RefCell<Vec<f64>>>) -> Element {
        let rt = use_slider_context().0;
        *out.borrow_mut() = rt.current_values();
        rsx! {}
    }

    #[component]
    fn NanSliderApp(out: Rc<RefCell<Vec<f64>>>) -> Element {
        rsx! {
            SliderRoot {
                id: "fm-col-1-nan-slider",
                value: SliderValue::Single(f64::NAN),
                min: 10.0,
                max: 100.0,
                SliderTrack { SliderIndicator {} }
                SliderThumb { index: 0 }
                NanProbe { out }
            }
        }
    }

    let nan_out = Rc::new(RefCell::new(Vec::new()));
    let mut nan_dom = VirtualDom::new_with_props(
        NanSliderApp,
        NanSliderAppProps {
            out: nan_out.clone(),
        },
    );
    nan_dom.rebuild_in_place();
    nan_dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(*nan_out.borrow(), vec![10.0]);
}

#[cfg(feature = "native")]
#[test]
fn slider_native_controlled_rejection_preserves_aria_valuenow() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, focus_node, mount_native_scenario, send_key_and_pump,
    };
    use keyboard_types::{Code, Key, NamedKey};

    #[component]
    fn NativeControlledRejectionScenario() -> Element {
        let mut last_proposed = use_signal(String::new);
        rsx! {
            div {
                div { id: "ctrl-proposed", "data-val": "{last_proposed}" }
                SliderRoot {
                    id: "ctrl-slider",
                    value: SliderValue::Single(25.0),
                    min: 0.0,
                    max: 100.0,
                    step: 1.0,
                    on_value_change: move |next: SliderValue| {
                        let first = next.to_vec().first().copied().unwrap_or_default();
                        last_proposed.set(format!("{first}"));
                    },
                    SliderTrack { SliderIndicator {} }
                    SliderThumb {
                        id: "ctrl-slider-thumb",
                        index: 0,
                        aria_label: "Controlled".to_string(),
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeControlledRejectionScenario);
    assert_eq!(
        harness
            .attr("#ctrl-slider-thumb", "aria-valuenow")
            .as_deref(),
        Some("25")
    );

    focus_node(&mut harness, "#ctrl-slider-thumb");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );

    assert_eq!(
        harness.attr("#ctrl-proposed", "data-val").as_deref(),
        Some("26"),
        "on_value_change must emit proposed value 26"
    );
    assert_eq!(
        harness
            .attr("#ctrl-slider-thumb", "aria-valuenow")
            .as_deref(),
        Some("25"),
        "rejected controlled slider must retain aria-valuenow=25"
    );
}

#[cfg(feature = "native")]
#[test]
fn slider_native_post_mount_prop_updates_and_disabled_guard() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, click_and_pump, click_at_and_pump, focus_node, mount_native_scenario,
        send_key_and_pump,
    };
    use keyboard_types::{Code, Key, NamedKey};

    #[component]
    fn PostMountSliderScenario() -> Element {
        let mut disabled = use_signal(|| false);
        let mut min = use_signal(|| 0.0_f64);
        let mut max = use_signal(|| 100.0_f64);

        rsx! {
            div {
                style: "width: 320px; padding: 16px;",
                button {
                    id: "slider-update-bounds",
                    style: "width: 100px; height: 28px; display: block;",
                    onclick: move |_| {
                        min.set(10.0);
                        max.set(200.0);
                    },
                    "Update Bounds"
                }
                button {
                    id: "slider-disable-btn",
                    style: "width: 100px; height: 28px; display: block;",
                    onclick: move |_| disabled.set(true),
                    "Disable"
                }
                SliderRoot {
                    id: "fm-w2-sld-root",
                    default_value: SliderValue::Single(50.0),
                    min: min(),
                    max: max(),
                    step: 5.0,
                    disabled: disabled(),
                    style: "width: 200px; height: 24px; display: flex; align-items: center; position: relative;",
                    SliderTrack {
                        id: "fm-w2-sld-track",
                        style: "width: 200px; height: 8px; position: relative;",
                        SliderIndicator { id: "fm-w2-sld-range" }
                    }
                    SliderThumb {
                        id: "fm-w2-sld-thumb",
                        index: 0,
                        aria_label: "Level".to_string(),
                        style: "width: 16px; height: 16px; display: block;",
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(PostMountSliderScenario);

    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "aria-valuemin").as_deref(),
        Some("0")
    );
    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "aria-valuemax").as_deref(),
        Some("100")
    );
    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "aria-valuenow").as_deref(),
        Some("50")
    );
    assert_eq!(harness.attr("#fm-w2-sld-thumb", "data-disabled"), None);

    focus_node(&mut harness, "#fm-w2-sld-thumb");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "aria-valuenow").as_deref(),
        Some("55"),
        "enabled slider must step on ArrowRight"
    );

    click_and_pump(&mut harness, "#slider-update-bounds");
    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "aria-valuemin").as_deref(),
        Some("10"),
        "FM-W2-SLD: post-mount min update must propagate to SliderThumb aria-valuemin"
    );
    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "aria-valuemax").as_deref(),
        Some("200"),
        "FM-W2-SLD: post-mount max update must propagate to SliderThumb aria-valuemax"
    );

    click_and_pump(&mut harness, "#slider-disable-btn");
    assert_eq!(
        harness.attr("#fm-w2-sld-root", "data-disabled").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "data-disabled").as_deref(),
        Some(""),
        "FM-W2-SLD: post-mount disabled=true must propagate to SliderThumb data-disabled"
    );
    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "aria-disabled").as_deref(),
        Some("true")
    );

    // Keyboard stepping must be blocked once disabled.
    focus_node(&mut harness, "#fm-w2-sld-thumb");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "aria-valuenow").as_deref(),
        Some("55"),
        "FM-W2-SLD: keyboard stepping must be blocked after post-mount disabled=true"
    );

    // Pointer track click must be blocked once disabled.
    let track_rect = harness.layout_rect("#fm-w2-sld-track");
    click_at_and_pump(
        &mut harness,
        track_rect.x + track_rect.width * 0.9,
        track_rect.y + track_rect.height * 0.5,
    );
    assert_eq!(
        harness.attr("#fm-w2-sld-thumb", "aria-valuenow").as_deref(),
        Some("55"),
        "FM-W2-SLD: pointer stepping must be blocked after post-mount disabled=true"
    );
}

#[cfg(feature = "native")]
#[test]
fn p1_slider_dynamic_dir_orientation_inverted_drops_stale_axis_styles() {
    use crate::common::native_fixture::*;

    #[component]
    fn DynamicSliderAxisScenario() -> Element {
        let mut dir = use_signal(|| Direction::Ltr);
        let mut orientation = use_signal(|| Orientation::Horizontal);
        let mut inverted = use_signal(|| false);

        rsx! {
            div { style: "width: 320px; padding: 16px;",
                button {
                    id: "p1-sld-rtl",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| dir.set(Direction::Rtl),
                    "RTL"
                }
                button {
                    id: "p1-sld-vertical",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| orientation.set(Orientation::Vertical),
                    "Vertical"
                }
                button {
                    id: "p1-sld-invert",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| inverted.set(true),
                    "Invert"
                }
                SliderRoot {
                    id: "p1-sld-root",
                    default_value: SliderValue::Single(25.0),
                    min: 0.0,
                    max: 100.0,
                    dir: Some(dir()),
                    orientation: orientation(),
                    inverted: inverted(),
                    thumb_alignment: SliderThumbAlignment::Exact,
                    style: "width: 200px; height: 200px; position: relative;",
                    SliderTrack {
                        id: "p1-sld-track",
                        style: "width: 200px; height: 200px; position: relative;",
                        SliderIndicator { id: "p1-sld-range", style: "background: blue;" }
                        SliderMark { id: "p1-sld-tick", value: 50.0, style: "background: gray;" }
                        SliderMarkLabel { id: "p1-sld-tick-label", value: 50.0, style: "color: black;", "50" }
                    }
                    SliderThumb {
                        id: "p1-sld-thumb",
                        index: 0,
                        style: "width: 16px; height: 16px;",
                    }
                    SliderThumbLabel {
                        id: "p1-sld-thumb-label",
                        index: 0,
                        style: "color: black;",
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(DynamicSliderAxisScenario);

    // Initial: Horizontal + LTR -> left + width + explicit auto resets on unused inset axes
    let r_ltr = harness.attr("#p1-sld-range", "style").unwrap_or_default();
    assert!(
        r_ltr.contains("left: 0%;")
            && r_ltr.contains("right: auto;")
            && r_ltr.contains("width: 25%;")
            && r_ltr.contains("height: 100%;")
            && r_ltr.contains("background: blue"),
        "got: {r_ltr}"
    );

    // Toggle to RTL -> right active, left explicitly reset to auto across all 5 slider parts
    click_and_pump(&mut harness, "#p1-sld-rtl");
    let r_rtl = harness.attr("#p1-sld-range", "style").unwrap_or_default();
    assert!(
        r_rtl.contains("right: 0%;") && r_rtl.contains("left: auto;"),
        "stale left leaked on range: {r_rtl}"
    );
    let t_rtl = harness.attr("#p1-sld-thumb", "style").unwrap_or_default();
    assert!(
        t_rtl.contains("right: 25%;") && t_rtl.contains("left: auto;") && t_rtl.contains("width: 16px;"),
        "stale left leaked or consumer style lost on thumb: {t_rtl}"
    );
    let tk_rtl = harness.attr("#p1-sld-tick", "style").unwrap_or_default();
    assert!(
        tk_rtl.contains("right: 50%;") && tk_rtl.contains("left: auto;"),
        "stale left leaked on tick: {tk_rtl}"
    );
    let tkl_rtl = harness
        .attr("#p1-sld-tick-label", "style")
        .unwrap_or_default();
    assert!(
        tkl_rtl.contains("right: 50%;") && tkl_rtl.contains("left: auto;"),
        "stale left leaked on tick label: {tkl_rtl}"
    );
    let thl_rtl = harness
        .attr("#p1-sld-thumb-label", "style")
        .unwrap_or_default();
    assert!(
        thl_rtl.contains("right: 25%;") && thl_rtl.contains("left: auto;"),
        "stale left leaked on thumb label: {thl_rtl}"
    );

    // Toggle to Vertical (!inverted) -> bottom + height, right reset to auto and width reset to 100%
    click_and_pump(&mut harness, "#p1-sld-vertical");
    let r_vert = harness.attr("#p1-sld-range", "style").unwrap_or_default();
    assert!(
        r_vert.contains("bottom: 0%;")
            && r_vert.contains("height: 25%;")
            && r_vert.contains("right: auto;")
            && r_vert.contains("width: 100%;"),
        "got: {r_vert}"
    );

    // Toggle to Vertical + inverted -> top + height, bottom explicitly reset to auto
    click_and_pump(&mut harness, "#p1-sld-invert");
    let r_vinv = harness.attr("#p1-sld-range", "style").unwrap_or_default();
    assert!(
        r_vinv.contains("top: 0%;") && r_vinv.contains("bottom: auto;"),
        "stale bottom leaked on inverted vertical range: {r_vinv}"
    );
}
