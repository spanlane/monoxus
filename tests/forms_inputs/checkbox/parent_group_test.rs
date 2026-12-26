use dioxus::prelude::*;
use monoxus::Checkbox;

#[cfg(feature = "native")]
use crate::common;

#[test]
fn checkbox_parent_group_vdom_mounts() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Checkbox::Group {
                all_values: Some(vec!["a".into(), "b".into()]),
                default_values: vec!["a".into()],
                Checkbox {
                    parent: true,
                    Checkbox::Indicator { keep_mounted: true }
                }
                Checkbox { value: "a", Checkbox::Indicator {} }
                Checkbox { value: "b", Checkbox::Indicator {} }
            }
        }
    });
    dom.rebuild_in_place();
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use common::native_fixture::*;
    use keyboard_types::{Code, Key};
    use monoxus::foundation::form::collect_form_data;

    #[component]
    fn ParentGroupApp() -> Element {
        let mut values = use_signal(|| vec!["gala".to_string()]);
        let all = vec![
            "fuji".to_string(),
            "gala".to_string(),
            "granny".to_string(),
        ];
        rsx! {
            form {
                id: "parent-cb-form",
                Checkbox::Group {
                    id: "apple-group",
                    name: "apples",
                    all_values: Some(all),
                    values: values(),
                    on_values_change: move |next: Vec<String>| values.set(next),
                    Checkbox {
                        id: "cb-parent",
                        parent: true,
                        unchecked_value: "none",
                        Checkbox::Indicator { id: "ind-parent", keep_mounted: true }
                    }
                    Checkbox { id: "cb-fuji", value: "fuji", Checkbox::Indicator {} }
                    Checkbox { id: "cb-gala", value: "gala", Checkbox::Indicator {} }
                    Checkbox { id: "cb-granny", value: "granny", disabled: true, Checkbox::Indicator {} }
                }
            }
        }
    }

    #[test]
    fn native_checkbox_parent_cycle_aria_controls_and_disabled_preservation() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(ParentGroupApp);
        advance_frame_and_pump(&mut harness, 0.016);

        let parent_id = harness.node("#cb-parent");
        {
            let base = harness.base();
            let p = base.get_node(parent_id).unwrap();
            assert_eq!(p.attr("data-parent".into()), Some(""));
            assert_eq!(p.attr("aria-checked".into()), Some("mixed"));
            assert_eq!(p.attr("data-indeterminate".into()), Some(""));
            assert_eq!(p.attr("data-checked".into()), None);
            assert_eq!(p.attr("data-unchecked".into()), None);
            assert_eq!(
                p.attr("aria-controls".into()),
                Some("cb-fuji cb-gala cb-granny")
            );
        }

        // Hidden input for parent must suppress name and unchecked_value hidden input
        let initial_form = collect_form_data("parent-cb-form").expect("form data");
        assert_eq!(
            initial_form,
            vec![("apples".to_string(), "gala".to_string())]
        );

        // Cycle 1: mixed [gala] -> all enabled checked [gala, fuji] (granny disabled stays unchecked)
        click_and_pump(&mut harness, "#cb-parent");
        {
            let base = harness.base();
            let fuji = base.get_node(harness.node("#cb-fuji")).unwrap();
            let gala = base.get_node(harness.node("#cb-gala")).unwrap();
            let granny = base.get_node(harness.node("#cb-granny")).unwrap();
            assert_eq!(fuji.attr("data-checked".into()), Some(""));
            assert_eq!(gala.attr("data-checked".into()), Some(""));
            assert_eq!(granny.attr("data-unchecked".into()), Some(""));
        }

        // Cycle 2: all enabled checked -> all enabled unchecked []
        click_and_pump(&mut harness, "#cb-parent");
        {
            let base = harness.base();
            let p = base.get_node(parent_id).unwrap();
            assert_eq!(p.attr("aria-checked".into()), Some("false"));
            assert_eq!(p.attr("data-unchecked".into()), Some(""));
            assert_eq!(p.attr("data-indeterminate".into()), None);
        }

        // Cycle 3: all enabled unchecked -> restores remembered mixed [gala]
        click_and_pump(&mut harness, "#cb-parent");
        {
            let base = harness.base();
            let p = base.get_node(parent_id).unwrap();
            assert_eq!(p.attr("aria-checked".into()), Some("mixed"));
            assert_eq!(p.attr("data-indeterminate".into()), Some(""));
            let fuji = base.get_node(harness.node("#cb-fuji")).unwrap();
            let gala = base.get_node(harness.node("#cb-gala")).unwrap();
            assert_eq!(fuji.attr("data-unchecked".into()), Some(""));
            assert_eq!(gala.attr("data-checked".into()), Some(""));
        }
    }

    #[component]
    fn StandaloneFeaturesApp() -> Element {
        let mut checked = use_signal(|| Checkbox::CheckedState::Unchecked);
        rsx! {
            form {
                id: "standalone-cb-form",
                Checkbox {
                    id: "cb-indet",
                    name: "indet",
                    indeterminate: true,
                    required: true,
                    Checkbox::Indicator { id: "ind-indet", keep_mounted: true }
                }
                Checkbox {
                    id: "cb-unchecked-val",
                    name: "newsletter",
                    value: "yes",
                    unchecked_value: "no",
                    checked: checked(),
                    on_checked_change: move |next| checked.set(next),
                    Checkbox::Indicator { id: "ind-keep", keep_mounted: true }
                }
                Checkbox {
                    id: "cb-non-native",
                    native_button: false,
                    Checkbox::Indicator {}
                }
                Checkbox {
                    id: "cb-non-native-disabled",
                    native_button: false,
                    disabled: true,
                    Checkbox::Indicator {}
                }
            }
        }
    }

    #[test]
    fn native_checkbox_indeterminate_unchecked_value_and_non_native() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(StandaloneFeaturesApp);
        advance_frame_and_pump(&mut harness, 0.016);

        // Indeterminate: mutually exclusive data-indeterminate + hidden input data-indeterminate + indicator data-required
        {
            let base = harness.base();
            let cb = base.get_node(harness.node("#cb-indet")).unwrap();
            assert_eq!(cb.attr("aria-checked".into()), Some("mixed"));
            assert_eq!(cb.attr("data-indeterminate".into()), Some(""));
            assert_eq!(cb.attr("data-checked".into()), None);
            assert_eq!(cb.attr("data-unchecked".into()), None);

            let hidden = base.get_node(harness.node("#cb-indet-input")).unwrap();
            assert_eq!(hidden.attr("data-indeterminate".into()), Some(""));

            let ind = base.get_node(harness.node("#ind-indet")).unwrap();
            assert_eq!(ind.attr("data-indeterminate".into()), Some(""));
            assert_eq!(ind.attr("data-required".into()), Some(""));
        }

        // Unchecked standalone with unchecked_value="no" submits ("newsletter", "no"), indicator keep_mounted stays mounted
        assert_eq!(
            collect_form_data("standalone-cb-form").expect("initial form data"),
            vec![("newsletter".to_string(), "no".to_string())]
        );
        {
            let base = harness.base();
            let ind_keep = base.get_node(harness.node("#ind-keep")).unwrap();
            assert_eq!(ind_keep.attr("data-unchecked".into()), Some(""));
        }

        // Checking switches form value to "yes" and removes unchecked_value hidden input
        click_and_pump(&mut harness, "#cb-unchecked-val");
        assert_eq!(
            collect_form_data("standalone-cb-form").expect("checked form data"),
            vec![("newsletter".to_string(), "yes".to_string())]
        );

        // Non-native button renders <span> with tabindex and toggles on Space
        {
            let base = harness.base();
            let nn = base.get_node(harness.node("#cb-non-native")).unwrap();
            assert_eq!(&*nn.element_data().unwrap().name.local, "span");
            assert_eq!(nn.attr("tabindex".into()), Some("0"));
            assert_eq!(nn.attr("type".into()), None);

            let nnd = base
                .get_node(harness.node("#cb-non-native-disabled"))
                .unwrap();
            assert_eq!(nnd.attr("tabindex".into()), Some("-1"));
            assert_eq!(nnd.attr("aria-disabled".into()), Some("true"));
            assert_eq!(nnd.attr("disabled".into()), None);
        }
        focus_node(&mut harness, "#cb-non-native");
        send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
        {
            let base = harness.base();
            let nn = base.get_node(harness.node("#cb-non-native")).unwrap();
            assert_eq!(nn.attr("aria-checked".into()), Some("true"));
            assert_eq!(nn.attr("data-checked".into()), Some(""));
        }
    }
}
