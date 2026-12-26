use monoxus::foundation::compose::project_attrs_as_child;
use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::{compose::Slottable, shared::ScopeHandle};
use monoxus_dom_navigation::progress::{
    Indicator, PROGRESS_PARTS, Progress, ProgressPart, ProgressRoot, ProgressState,
    ProgressValidation, use_progress_context,
};

#[test]
fn public_progress_parts_and_aliases_are_stable() {
    assert_eq!(
        PROGRESS_PARTS,
        [
            ProgressPart::Root,
            ProgressPart::Track,
            ProgressPart::Indicator,
            ProgressPart::Label,
            ProgressPart::Value,
        ]
    );
    assert_eq!(PROGRESS_PARTS[0].as_str(), "root");
    assert_eq!(PROGRESS_PARTS[1].as_str(), "track");
    assert_eq!(PROGRESS_PARTS[2].as_str(), "indicator");
    assert_eq!(PROGRESS_PARTS[3].as_str(), "label");
    assert_eq!(PROGRESS_PARTS[4].as_str(), "value");
}

#[test]
fn public_progress_contract_normalizes_and_omits_invalid_optional_values() {
    let scope = ScopeHandle::root("public-progress");
    let invalid = Progress::new(scope.clone(), Some(f64::NAN), 0.0);
    assert_eq!(invalid.max(), 100.0);
    assert_eq!(invalid.value(), None);
    assert_eq!(invalid.state(), ProgressState::Indeterminate);
    assert_eq!(
        invalid.validation_issues(),
        &[
            ProgressValidation::InvalidMax,
            ProgressValidation::InvalidValue
        ]
    );

    let attrs = invalid.root(None, false);
    assert_eq!(attrs.role, "progressbar");
    assert_eq!(attrs.aria_valuenow, None);
    assert_eq!(attrs.aria_valuetext, None);
    assert_eq!(attrs.data_value, None);
    assert_eq!(attrs.data_indeterminate, Some(""));
}

#[test]
fn public_progress_label_and_projection_contract() {
    let progress = Progress::new(ScopeHandle::root("public-progress"), Some(25.0), 100.0);
    let attrs = progress.root(Some("one quarter".to_string()), false);
    assert_eq!(attrs.aria_valuetext.as_deref(), Some("one quarter"));

    let (target, projected, content) =
        project_attrs_as_child(&attrs, "section", Slottable::new("child"));
    assert_eq!(target, "section");
    assert_eq!(projected.data_state, "loading");
    assert_eq!(content, "child");
}

#[component]
fn ProgressComponentScenario() -> Element {
    rsx! {
        Progress {
            id: "public-progress",
            value: 50.0,
            Indicator { id: "public-indicator" }
        }
    }
}

#[test]
fn progress_component_and_indicator_alias_mount() {
    let mut dom = VirtualDom::new(ProgressComponentScenario);
    dom.rebuild_in_place();
}

#[derive(Clone, Debug, Default, PartialEq)]
struct ProgressProbeResult {
    root_role: Option<String>,
    root_now: Option<String>,
    root_text: Option<String>,
    root_state: Option<String>,
    indicator_state: Option<String>,
    indicator_value: Option<String>,
}

#[component]
fn ProgressProbe(result: Rc<RefCell<ProgressProbeResult>>) -> Element {
    let context = use_progress_context();
    let runtime = context.runtime();
    let root = runtime.root(None);
    let indicator = runtime.indicator();
    *result.borrow_mut() = ProgressProbeResult {
        root_role: Some(root.role.to_string()),
        root_now: root.aria_valuenow,
        root_text: root.aria_valuetext,
        root_state: Some(root.data_state.to_string()),
        indicator_state: Some(indicator.data_state.to_string()),
        indicator_value: indicator.data_value,
    };
    rsx! {}
}

#[component]
fn ProgressProbeScenario(result: Rc<RefCell<ProgressProbeResult>>) -> Element {
    rsx! {
        ProgressRoot {
            value: 25.0,
            max: 100.0,
            ProgressProbe { result }
        }
    }
}

#[test]
fn public_context_keeps_root_and_indicator_contract_synchronized() {
    let result = Rc::new(RefCell::new(ProgressProbeResult::default()));
    let mut dom = VirtualDom::new_with_props(
        ProgressProbeScenario,
        ProgressProbeScenarioProps {
            result: result.clone(),
        },
    );
    dom.rebuild_in_place();

    assert_eq!(
        *result.borrow(),
        ProgressProbeResult {
            root_role: Some("progressbar".to_string()),
            root_now: Some("25".to_string()),
            root_text: Some("25%".to_string()),
            root_state: Some("loading".to_string()),
            indicator_state: Some("loading".to_string()),
            indicator_value: Some("25".to_string()),
        }
    );
}

#[test]
fn progress_root_skips_unchanged_runtime_signal_update() {
    use std::cell::Cell;

    #[derive(Clone)]
    struct RenderCounter(Rc<Cell<usize>>);
    impl PartialEq for RenderCounter {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    #[component]
    fn ProgressCountProbe(counter: RenderCounter) -> Element {
        let ctx = use_progress_context();
        let _rt = ctx.runtime();
        counter.0.set(counter.0.get() + 1);
        rsx! {}
    }

    #[component]
    fn ProgressL2Host(
        counter: RenderCounter,
        tick_out: Rc<RefCell<Option<Signal<u32>>>>,
        val_out: Rc<RefCell<Option<Signal<f64>>>>,
    ) -> Element {
        let tick = use_signal(|| 0_u32);
        let val = use_signal(|| 50.0_f64);
        *tick_out.borrow_mut() = Some(tick);
        *val_out.borrow_mut() = Some(val);
        let _ = tick();

        rsx! {
            ProgressRoot {
                value: val(),
                max: 100.0,
                ProgressCountProbe { counter }
            }
        }
    }

    let counter = RenderCounter(Rc::new(Cell::new(0)));
    let tick_out = Rc::new(RefCell::new(None));
    let val_out = Rc::new(RefCell::new(None));

    let mut dom = VirtualDom::new_with_props(
        ProgressL2Host,
        ProgressL2HostProps {
            counter: counter.clone(),
            tick_out: tick_out.clone(),
            val_out: val_out.clone(),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(counter.0.get(), 1);

    let mut tick = tick_out.borrow().expect("tick captured");
    dom.in_scope(ScopeId::APP, || tick.set(1));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        counter.0.get(),
        1,
        "L-2: ProgressRoot unchanged parent re-render must not force child re-render"
    );

    let mut val = val_out.borrow().expect("val captured");
    dom.in_scope(ScopeId::APP, || val.set(75.0));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        counter.0.get(),
        2,
        "L-2: ProgressRoot value change must propagate to ProgressContext subscribers"
    );
}

mod progress_min_tests {
    use std::{cell::RefCell, rc::Rc};

    use dioxus::prelude::*;
    use monoxus::foundation;
    use monoxus_dom_navigation::progress;

    use crate::common::vdom::{flush_vdom, mount_with_props};

    fn poll_once<F: std::future::Future>(fut: F) {
        let waker = std::task::Waker::noop();
        let mut cx = std::task::Context::from_waker(waker);
        let mut fut = std::pin::pin!(fut);
        let _ = std::pin::Pin::as_mut(&mut fut).poll(&mut cx);
    }

    fn pump_vdom(dom: &mut VirtualDom) {
        for _ in 0..4 {
            poll_once(dom.wait_for_work());
            flush_vdom(dom);
        }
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

    #[derive(Clone, Debug, Default, PartialEq)]
    struct ProgressMinSnapshot {
        root_valuemin: Option<String>,
        root_valuemax: Option<String>,
        root_valuenow: Option<String>,
        root_data_min: Option<String>,
        indicator_data_min: Option<String>,
        runtime_min: f64,
        runtime_percentage: Option<f64>,
        validation_issues: Vec<progress::ProgressValidation>,
    }

    #[component]
    fn ProgressMinProbe(out: PtrSlot<ProgressMinSnapshot>) -> Element {
        let ctx = progress::use_progress_context();
        let rt = ctx.runtime();
        let mut snap = out.0.borrow_mut();
        snap.runtime_min = rt.min();
        snap.runtime_percentage = rt.percentage();
        snap.validation_issues = rt.progress().validation_issues().to_vec();
        rsx! {}
    }

    #[component]
    fn ProgressMinApp(
        min: f64,
        max: f64,
        value: Option<f64>,
        out: PtrSlot<ProgressMinSnapshot>,
    ) -> Element {
        let out_root = out.clone();
        let out_ind = out.clone();
        let out_probe = out;

        rsx! {
            progress::ProgressRoot {
                id: "prog-min-root",
                min,
                max,
                value,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    {
                        let mut snap = out_root.0.borrow_mut();
                        snap.root_valuemin = extract_attr(&attrs, "aria-valuemin");
                        snap.root_valuemax = extract_attr(&attrs, "aria-valuemax");
                        snap.root_valuenow = extract_attr(&attrs, "aria-valuenow");
                        snap.root_data_min = extract_attr(&attrs, "data-min");
                    }
                    let ind_slot = out_ind.clone();
                    let probe_slot = out_probe.clone();
                    rsx! {
                        div { ..attrs,
                            ProgressMinProbe { out: probe_slot }
                            progress::ProgressIndicator {
                                id: "prog-min-indicator",
                                child: Callback::new(move |ind_attrs: Vec<Attribute>| {
                                    ind_slot.0.borrow_mut().indicator_data_min =
                                        extract_attr(&ind_attrs, "data-min");
                                    rsx! { div { ..ind_attrs } }
                                }),
                            }
                        }
                    }
                }),
            }
        }
    }

    #[test]
    fn item8_progress_min_attributes_percentage_and_nan_validation() {
        let valid_out = PtrSlot::new(ProgressMinSnapshot::default());
        let mut dom_valid = mount_with_props(
            ProgressMinApp,
            ProgressMinAppProps {
                min: 10.0,
                max: 50.0,
                value: Some(30.0),
                out: valid_out.clone(),
            },
        );
        pump_vdom(&mut dom_valid);

        {
            let snap = valid_out.0.borrow();
            assert_eq!(snap.root_valuemin.as_deref(), Some("10"));
            assert_eq!(snap.root_valuemax.as_deref(), Some("50"));
            assert_eq!(snap.root_valuenow.as_deref(), Some("30"));
            assert_eq!(snap.root_data_min.as_deref(), Some("10"));
            assert_eq!(snap.indicator_data_min.as_deref(), Some("10"));
            assert_eq!(snap.runtime_min, 10.0);
            assert_eq!(snap.runtime_percentage, Some(50.0));
            assert!(snap.validation_issues.is_empty());
        }

        let diag_guard = foundation::diagnostics::capture_diagnostics();
        let nan_out = PtrSlot::new(ProgressMinSnapshot::default());
        let mut dom_nan = mount_with_props(
            ProgressMinApp,
            ProgressMinAppProps {
                min: f64::NAN,
                max: 100.0,
                value: Some(25.0),
                out: nan_out.clone(),
            },
        );
        pump_vdom(&mut dom_nan);

        {
            let snap = nan_out.0.borrow();
            assert_eq!(snap.runtime_min, 0.0);
            assert_eq!(snap.root_valuemin.as_deref(), Some("0"));
            assert_eq!(snap.root_data_min.as_deref(), Some("0"));
            assert_eq!(snap.indicator_data_min.as_deref(), Some("0"));
            assert!(
                snap.validation_issues
                    .contains(&progress::ProgressValidation::InvalidMin),
                "expected ProgressValidation::InvalidMin, got {:?}",
                snap.validation_issues
            );
        }

        let diags = diag_guard.take();
        assert!(
            diags.iter().any(|d| {
                d.kind == foundation::diagnostics::DiagnosticKind::InvalidProp
                    && d.component == "Progress"
                    && d.prop == "min"
            }),
            "expected InvalidProp diagnostic for Progress.min, got {diags:?}"
        );
    }
}
