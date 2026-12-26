use monoxus::foundation::{shared::ScopeHandle, state::DataState};
use monoxus_dom_navigation::collapsible::{COLLAPSIBLE_PARTS, Collapsible, CollapsiblePart, CollapsibleRelationships};

#[test]
fn collapsible_part_inventory_matches_exhaustive_surface() {
    let parts: Vec<_> = Collapsible::parts()
        .iter()
        .map(CollapsiblePart::as_str)
        .collect();
    assert_eq!(parts, vec!["root", "trigger", "content", "panel"]);
    assert_eq!(COLLAPSIBLE_PARTS.len(), 4);
}

#[test]
fn collapsible_relationships_produce_deterministic_ids() {
    let scope = ScopeHandle::root("collapsible-test").child("main");
    let relationships = CollapsibleRelationships::new(scope.clone());

    assert_eq!(relationships.scope(), &scope);
    assert_eq!(relationships.root_id(), scope.token());
    assert_eq!(relationships.trigger_id(), scope.qualify("trigger"));
    assert_eq!(relationships.content_id(), scope.qualify("content"));
}

#[test]
fn collapsible_attributes_publish_wai_aria_and_data_attributes() {
    let scope = ScopeHandle::root("collapsible-test").child("attrs");
    let mut collapsible = Collapsible::new(scope.clone(), false);

    // Initial closed state
    let root_attrs = collapsible.root();
    assert_eq!(root_attrs.id(), scope.token());
    assert_eq!(root_attrs.data_state(), DataState::Closed);
    assert_eq!(root_attrs.data_state_str(), "closed");
    assert!(!root_attrs.is_disabled());

    let trigger_attrs = collapsible.trigger();
    assert_eq!(trigger_attrs.id(), scope.qualify("trigger"));
    assert_eq!(trigger_attrs.aria_controls(), None);
    assert_eq!(trigger_attrs.target_content_id(), scope.qualify("content"));
    assert_eq!(trigger_attrs.aria_expanded(), "false");
    assert_eq!(trigger_attrs.data_state(), DataState::Closed);
    assert_eq!(trigger_attrs.data_state_str(), "closed");
    assert!(!trigger_attrs.is_disabled());

    let content_attrs = collapsible.content();
    assert_eq!(content_attrs.id(), scope.qualify("content"));
    assert_eq!(content_attrs.data_state(), DataState::Closed);
    assert_eq!(content_attrs.data_state_str(), "closed");
    assert!(content_attrs.is_hidden());
    assert!(!content_attrs.is_disabled());

    // Toggle open
    let changed = collapsible.set_open(true);
    assert!(changed);
    assert!(collapsible.is_open());

    let trigger_open = collapsible.trigger();
    assert_eq!(
        trigger_open.aria_controls(),
        Some(scope.qualify("content").as_str())
    );
    assert_eq!(trigger_open.aria_expanded(), "true");
    assert_eq!(trigger_open.data_state(), DataState::Open);
    assert_eq!(trigger_open.data_state_str(), "open");

    let content_open = collapsible.content();
    assert_eq!(content_open.data_state(), DataState::Open);
    assert_eq!(content_open.data_state_str(), "open");
    assert!(!content_open.is_hidden());
}

#[test]
fn collapsible_disabled_cascades_to_trigger_and_content() {
    let scope = ScopeHandle::root("collapsible-test").child("disabled");
    let collapsible = Collapsible::new(scope.clone(), true).with_disabled(true);

    assert!(collapsible.is_disabled());
    assert!(collapsible.root().is_disabled());
    assert!(collapsible.trigger().is_disabled());
    assert!(collapsible.content().is_disabled());
}

#[test]
fn collapsible_toggle_transition_idempotency() {
    let scope = ScopeHandle::root("collapsible-test").child("toggle");
    let mut collapsible = Collapsible::new(scope, false);

    assert!(!collapsible.is_open());
    assert!(collapsible.toggle());
    assert!(collapsible.is_open());
    assert!(collapsible.toggle());
    assert!(!collapsible.is_open());

    // Setting same state is idempotent
    assert!(!collapsible.set_open(false));
    assert!(!collapsible.is_open());
}


#[cfg(feature = "native")]
mod native_hidden_until_found_tests {
    use crate::common::native_fixture::*;
    use dioxus::prelude::*;
    use monoxus_dom_navigation::accordion::*;

    #[test]
    fn test_native_accordion_hidden_until_found_open_close_settled_round_trip() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        fn huf_accordion_scenario() -> Element {
            rsx! {
                style {
                    r#"
                    #w75-acc-huf-panel {{
                        height: 90px;
                        overflow: hidden;
                        transition: height 150ms ease;
                    }}
                    #w75-acc-huf-panel[data-starting-style],
                    #w75-acc-huf-panel[data-ending-style] {{
                        height: 0px;
                    }}
                    "#
                }
                AccordionRoot {
                    mode: AccordionMode::Single { collapsible: true },
                    hidden_until_found: true,
                    AccordionItem {
                        value: "item-1".to_string(),
                        AccordionHeader {
                            AccordionTrigger {
                                id: "w75-acc-huf-trig".to_string(),
                                "Toggle Item 1"
                            }
                        }
                        AccordionPanel {
                            id: "w75-acc-huf-panel".to_string(),
                            "Hidden until found accordion content"
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(huf_accordion_scenario);

        // Initial settled closed state: hidden="until-found" and data-starting-style="" persisted.
        assert_eq!(
            harness.attr("#w75-acc-huf-panel", "hidden").as_deref(),
            Some("until-found")
        );
        assert_eq!(
            harness
                .attr("#w75-acc-huf-panel", "data-starting-style")
                .as_deref(),
            Some("")
        );

        // Open -> hidden removed and data-starting-style clears once open settles.
        click_and_pump(&mut harness, "#w75-acc-huf-trig");
        advance_frame_and_pump(&mut harness, 0.20);
        assert_eq!(harness.attr("#w75-acc-huf-panel", "hidden"), None);
        assert_eq!(
            harness.attr("#w75-acc-huf-panel", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(harness.attr("#w75-acc-huf-panel", "data-starting-style"), None);

        // Close -> settle past 150ms transition -> hidden="until-found" and data-starting-style="" restored.
        click_and_pump(&mut harness, "#w75-acc-huf-trig");
        advance_frame_and_pump(&mut harness, 0.016);
        advance_frame_and_pump(&mut harness, 0.016);
        advance_frame_and_pump(&mut harness, 0.25);
        assert_eq!(
            harness.attr("#w75-acc-huf-panel", "hidden").as_deref(),
            Some("until-found")
        );
        assert_eq!(
            harness
                .attr("#w75-acc-huf-panel", "data-starting-style")
                .as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#w75-acc-huf-panel", "data-ending-style"), None);
    }
}
