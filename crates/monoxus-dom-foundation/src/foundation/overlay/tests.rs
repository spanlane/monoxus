use std::{cell::RefCell, rc::Rc};

use dioxus::{core::ScopeId, prelude::*};

use super::{
    DismissBehavior, DismissCallbacks, DismissConfig, DismissEvent, DismissLayer, FloatingLayer,
    FloatingReadiness, FocusGuards, FocusScope, GeometryVars, ModalLayerConfig, ModalLayerHandle,
    ModalShieldPolicy, OutsidePressPolicy, OverlayCoordinator, OverlayLayerSpec, PlacementAlign,
    PlacementSide, PortalHost, Presence, PresenceController, PresenceState, Rect, Size,
    active_overlay_layers_snapshot, dispatch_central_escape_event_for_test,
    ensure_active_overlay_layer, is_overlay_escape_consumed, is_topmost_overlay_layer,
    mark_overlay_escape_consumed, register_overlay_escape_handler,
    reset_overlay_coordinator_for_test, sync_overlay_layer_spec, unregister_active_overlay_layer,
    use_dismissable_layer, use_modal_layer, use_overlay_layer_registration,
};
use crate::foundation::shared::Direction;

#[test]
fn portal_hosts_resolve_local_then_inherited_then_default_host() {
    let inherited = PortalHost::named("dialog-root");

    assert_eq!(
        PortalHost::resolve(Some(PortalHost::named("popover-root")), Some(&inherited)),
        PortalHost::named("popover-root"),
    );
    assert_eq!(PortalHost::resolve(None, Some(&inherited)), inherited);
    assert_eq!(PortalHost::resolve(None, None), PortalHost::default_host());
    assert!(PortalHost::default_host().is_default_host());
    assert!(PortalHost::inline().is_inline());
}

#[test]
fn retained_presence_waits_for_completion_before_unmounting() {
    let mut presence = Presence::new(true).with_retained_mount(true);

    assert_eq!(presence.sync(false), PresenceState::Suspended);
    assert!(presence.is_mounted());
    assert!(presence.complete_unmount());
    assert_eq!(presence.state(), PresenceState::Unmounted);
    assert!(!presence.is_mounted());
    assert!(!presence.complete_unmount());

    assert_eq!(presence.sync(true), PresenceState::Mounted);
    assert!(presence.is_mounted());
}

#[test]
fn presence_controller_preserves_close_cycles_and_rejects_stale_completion_after_reopen() {
    let mut controller = PresenceController::new(true).with_retained_mount(true);

    let close = controller.sync(false);
    let first_cycle = close.started_close_cycle().unwrap();
    assert_eq!(close.state(), PresenceState::Suspended);
    assert!(close.should_render());
    assert_eq!(close.active_close_cycle(), Some(first_cycle));
    assert_eq!(controller.active_close_cycle(), Some(first_cycle));

    let rerender = controller.sync(false);
    assert_eq!(rerender.state(), PresenceState::Suspended);
    assert_eq!(rerender.started_close_cycle(), None);
    assert_eq!(rerender.active_close_cycle(), Some(first_cycle));

    let reopen = controller.sync(true);
    assert_eq!(reopen.state(), PresenceState::Mounted);
    assert_eq!(reopen.invalidated_close_cycle(), Some(first_cycle));
    assert_eq!(controller.active_close_cycle(), None);

    let second_cycle = controller.sync(false).started_close_cycle().unwrap();
    assert_ne!(second_cycle, first_cycle);
    assert!(!controller.complete_close_cycle(first_cycle));
    assert_eq!(controller.state(), PresenceState::Suspended);
    assert!(controller.complete_close_cycle(second_cycle));
    assert_eq!(controller.state(), PresenceState::Unmounted);
    assert!(!controller.should_render());
}

#[test]
fn focus_scope_tracks_activation_restore_and_branch_state() {
    let mut scope = FocusScope::new("content")
        .with_trap_focus(true)
        .with_loop_focus(true);
    scope.capture_restore_target(Some("trigger"));
    scope.set_autofocus_target(Some("content"));

    assert!(scope.register_branch("portal"));
    assert!(scope.activate().is_some());
    assert!(scope.is_active());
    assert!(scope.is_parent_paused());
    assert!(scope.focus("portal"));
    assert_eq!(scope.last_focused(), Some(&"portal"));
    assert_eq!(scope.restore_focus(), Some("trigger"));
    assert!(!scope.focus("outside"));
    assert_eq!(scope.deactivate(), Some("trigger"));
    assert!(!scope.is_active());
    assert!(!scope.is_parent_paused());
}

#[test]
fn focus_guards_reference_count_their_lifecycle() {
    let mut guards = FocusGuards::new("before", "after");

    assert_eq!(guards.retain_count(), 0);
    assert!(!guards.is_installed());
    assert_eq!(guards.retain(), 1);
    assert!(guards.is_installed());
    assert_eq!(guards.release(), 0);
    assert!(!guards.is_installed());
}

#[test]
fn dismiss_layers_account_for_stack_position_branch_exceptions_and_modal_state() {
    let mut dialog = DismissLayer::new("dialog").with_modal(true);
    let mut popover = DismissLayer::new("popover");
    let stack = ["dialog", "popover"];

    assert!(dialog.register_branch("dialog-portal"));
    assert!(dialog.contains(&"dialog-portal"));
    assert!(dialog.blocks_outside_interaction());
    assert!(dialog.should_dismiss_escape(&["dialog"]));
    assert!(!dialog.should_dismiss_escape(&stack));
    assert!(popover.register_branch("popover-branch"));
    assert!(popover.should_dismiss_escape(&["popover"]));
    assert!(popover.should_dismiss_outside_pointer(Some(&"outside"), &["popover"]));
    assert!(!popover.should_dismiss_outside_pointer(Some(&"popover-branch"), &["popover"]));
    assert!(popover.should_dismiss_outside_focus(Some(&"outside"), &["popover"]));
}

#[test]
fn floating_layers_publish_namespaced_geometry_variables() {
    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_direction(Direction::Rtl)
        .with_side_offset(8.0)
        .with_align_offset(4.0)
        .with_available_space(Size::new(120.0, 80.0))
        .with_namespace("dialog");
    let geometry = layer.geometry_vars(Rect::new(10.0, 20.0, 40.0, 16.0), Size::new(30.0, 12.0));

    assert_eq!(layer.data_side(), "bottom");
    assert_eq!(layer.data_align(), "start");
    assert_eq!(geometry.namespace(), "dialog");
    assert_eq!(geometry.x(), 24.0);
    assert_eq!(geometry.y(), 44.0);
    assert_eq!(geometry.transform_origin_x(), 26.0);
    assert_eq!(geometry.transform_origin_y(), 0.0);
    assert_eq!(geometry.available_width(), 120.0);
    assert_eq!(geometry.available_height(), 36.0);
    assert_eq!(geometry.get("--ui-dialog-floating-x"), Some(24.0));
    assert_eq!(geometry.get("--ui-dialog-available-width"), Some(120.0));
    assert_eq!(
        geometry.iter().collect::<Vec<_>>(),
        vec![
            ("--ui-dialog-floating-x".to_string(), 24.0),
            ("--ui-dialog-floating-y".to_string(), 44.0),
            ("--ui-dialog-transform-origin-x".to_string(), 26.0),
            ("--ui-dialog-transform-origin-y".to_string(), 0.0),
            ("--ui-dialog-available-width".to_string(), 120.0),
            ("--ui-dialog-available-height".to_string(), 36.0),
            ("--ui-dialog-anchor-width".to_string(), 40.0),
            ("--ui-dialog-anchor-height".to_string(), 16.0),
            ("--ui-dialog-content-width".to_string(), 30.0),
            ("--ui-dialog-content-height".to_string(), 12.0),
        ],
    );

    let monoxus_geometry = layer
        .with_css_prefix("monoxus")
        .geometry_vars(Rect::new(10.0, 20.0, 40.0, 16.0), Size::new(30.0, 12.0));
    assert_eq!(
        monoxus_geometry.get("--monoxus-dialog-floating-x"),
        Some(24.0)
    );
    assert_eq!(
        monoxus_geometry.get("--monoxus-dialog-available-width"),
        Some(120.0)
    );
    assert_eq!(
        GeometryVars::variable_name_with_prefix("monoxus", "dialog", "floating-x"),
        "--monoxus-dialog-floating-x"
    );
}

#[test]
fn floating_readiness_exposes_measurement_and_positioning_labels() {
    let measuring = FloatingReadiness::default();

    assert_eq!(measuring, FloatingReadiness::Measuring);
    assert_eq!(measuring.as_str(), "measuring");
    assert_eq!(measuring.positioning_state(), "unpositioned");
    assert!(!measuring.is_positioned());

    let ready = FloatingReadiness::from_is_positioned(true);
    assert_eq!(ready, FloatingReadiness::Ready);
    assert_eq!(ready.as_str(), "ready");
    assert_eq!(ready.positioning_state(), "positioned");
    assert!(ready.is_positioned());

    assert_eq!(
        FloatingReadiness::from_is_positioned(false),
        FloatingReadiness::Measuring,
    );

    let unpositioned = FloatingReadiness::unpositioned_style();
    assert!(unpositioned.contains("left: 0px"));
    assert!(unpositioned.contains("top: 0px"));
    assert!(unpositioned.contains("min-width: max-content"));
    assert!(unpositioned.contains("width: max-content"));
    assert!(unpositioned.contains("visibility: hidden"));
    assert!(unpositioned.contains("pointer-events: none"));

    assert_eq!(measuring.position_style(None), unpositioned);
    assert_eq!(ready.position_style(None), unpositioned);

    let placement = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_direction(Direction::Rtl)
        .with_side_offset(8.0)
        .with_align_offset(4.0)
        .with_available_space(Size::new(120.0, 80.0))
        .position(Rect::new(10.0, 20.0, 40.0, 16.0), Size::new(30.0, 12.0));
    let positioned = ready.position_style(Some(&placement));
    assert_eq!(
        positioned,
        "position: fixed; left: 0px; top: 0px; transform: translate(24px, 44px); visibility: visible; pointer-events: auto;",
    );
}

#[test]
fn geometry_vars_publish_css_values_and_compatibility_aliases() {
    let default_geometry = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_direction(Direction::Rtl)
        .with_side_offset(8.0)
        .with_align_offset(4.0)
        .with_available_space(Size::new(120.0, 80.0))
        .with_namespace("dialog")
        .geometry_vars(Rect::new(10.0, 20.0, 40.0, 16.0), Size::new(30.0, 12.0));

    assert_eq!(
        default_geometry.css_get("--ui-dialog-floating-x"),
        Some("24px".to_string())
    );
    assert_eq!(
        default_geometry.css_get("--ui-dialog-transform-origin-y"),
        Some("0px".to_string())
    );

    let geometry = default_geometry.with_css_prefix("monoxus");

    assert_eq!(
        geometry.css_get("--monoxus-dialog-floating-x"),
        Some("24px".to_string())
    );
    assert_eq!(
        geometry.css_get("--monoxus-dialog-transform-origin-y"),
        Some("0px".to_string())
    );
    assert_eq!(geometry.transform_origin_css_value(), "26px 0px");
    assert_eq!(
        geometry.css_iter().collect::<Vec<_>>(),
        vec![
            (
                "--monoxus-dialog-floating-x".to_string(),
                "24px".to_string()
            ),
            (
                "--monoxus-dialog-floating-y".to_string(),
                "44px".to_string()
            ),
            (
                "--monoxus-dialog-transform-origin-x".to_string(),
                "26px".to_string(),
            ),
            (
                "--monoxus-dialog-transform-origin-y".to_string(),
                "0px".to_string(),
            ),
            (
                "--monoxus-dialog-available-width".to_string(),
                "120px".to_string(),
            ),
            (
                "--monoxus-dialog-available-height".to_string(),
                "36px".to_string(),
            ),
            (
                "--monoxus-dialog-anchor-width".to_string(),
                "40px".to_string(),
            ),
            (
                "--monoxus-dialog-anchor-height".to_string(),
                "16px".to_string(),
            ),
            (
                "--monoxus-dialog-content-width".to_string(),
                "30px".to_string(),
            ),
            (
                "--monoxus-dialog-content-height".to_string(),
                "12px".to_string(),
            ),
        ],
    );
    assert_eq!(
        geometry
            .compatibility_alias_iter("radix-popover", "trigger")
            .collect::<Vec<_>>(),
        vec![
            (
                "--radix-popover-content-transform-origin".to_string(),
                "26px 0px".to_string(),
            ),
            (
                "--radix-popover-content-available-width".to_string(),
                "120px".to_string(),
            ),
            (
                "--radix-popover-content-available-height".to_string(),
                "36px".to_string(),
            ),
            (
                "--radix-popover-trigger-width".to_string(),
                "40px".to_string(),
            ),
            (
                "--radix-popover-trigger-height".to_string(),
                "16px".to_string(),
            ),
        ],
    );
}

#[test]
fn floating_layers_flip_to_the_opposite_side_and_publish_runtime_arrow_geometry() {
    let layer = FloatingLayer::new(PlacementSide::Top)
        .with_align(PlacementAlign::Start)
        .with_side_offset(8.0)
        .with_namespace("tooltip");
    let placement = layer.position_with_available_size(
        Rect::new(24.0, 8.0, 120.0, 38.0),
        Size::new(184.0, 72.0),
        Size::new(240.0, 140.0),
    );

    assert_eq!(placement.side(), PlacementSide::Bottom);
    assert_eq!(placement.align(), PlacementAlign::Start);
    assert_eq!(placement.geometry().x(), 24.0);
    assert_eq!(placement.geometry().y(), 54.0);
    assert_eq!(placement.arrow().x(), Some(60.0));
    assert_eq!(placement.arrow().y(), None);
    assert!(!placement.arrow().hidden());
    assert!(!placement.reference_hidden());
}

#[test]
fn floating_layers_hide_the_arrow_when_the_live_geometry_cannot_center_it() {
    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Center)
        .with_side_offset(8.0);
    let placement = layer.position_with_available_size(
        Rect::new(0.0, 30.0, 16.0, 20.0),
        Size::new(100.0, 40.0),
        Size::new(120.0, 120.0),
    );

    assert_eq!(placement.side(), PlacementSide::Bottom);
    assert!(placement.arrow().hidden());
    assert_eq!(placement.arrow().x(), None);
    assert_eq!(placement.arrow().y(), None);
    assert!(!placement.reference_hidden());
}

#[test]
fn floating_layers_can_hide_when_the_reference_detaches_from_the_viewport() {
    let visible = FloatingLayer::new(PlacementSide::Bottom).position_with_available_size(
        Rect::new(24.0, -8.0, 120.0, 38.0),
        Size::new(184.0, 72.0),
        Size::new(240.0, 140.0),
    );
    let hidden = FloatingLayer::new(PlacementSide::Bottom)
        .with_hide_when_detached(true)
        .position_with_available_size(
            Rect::new(24.0, -80.0, 120.0, 38.0),
            Size::new(184.0, 72.0),
            Size::new(240.0, 140.0),
        );

    assert!(!visible.reference_hidden());
    assert!(hidden.reference_hidden());
    assert!(hidden.arrow().hidden());
    assert_eq!(hidden.arrow().x(), None);
    assert_eq!(hidden.arrow().y(), None);
}

#[test]
fn floating_layers_keep_attached_popovers_offscreen_with_their_anchor() {
    let placement = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(12.0)
        .position_with_available_size(
            Rect::new(24.0, -198.0, 120.0, 35.0),
            Size::new(184.0, 209.0),
            Size::new(1280.0, 720.0),
        );

    assert_eq!(placement.side(), PlacementSide::Bottom);
    assert!(placement.geometry().y() < 0.0);
    assert_eq!(placement.geometry().y(), -151.0);
    assert!(!placement.reference_hidden());
}

// ---------------------------------------------------------------------------
// T2.3 OverlayCoordinator & Centralized Escape Regression Suite
// ---------------------------------------------------------------------------

#[test]
fn fm_esc_1_nested_child_and_parent_escape_dismisses_only_child_regardless_of_registration_order() {
    reset_overlay_coordinator_for_test();

    // Case A: Child Escape handler registered BEFORE Parent Escape handler (arbitrary order),
    // while coordinator stack open_order is [parent, child].
    ensure_active_overlay_layer("fm-esc-1-parent");
    ensure_active_overlay_layer("fm-esc-1-child");

    let parent_hits = Rc::new(RefCell::new(0usize));
    let child_hits = Rc::new(RefCell::new(0usize));

    register_overlay_escape_handler(
        "fm-esc-1-child",
        OverlayLayerSpec::new("fm-esc-1-child").with_parent(Some("fm-esc-1-parent")),
        {
            let child_hits = Rc::clone(&child_hits);
            move || {
                *child_hits.borrow_mut() += 1;
            }
        },
    );
    register_overlay_escape_handler(
        "fm-esc-1-parent",
        OverlayLayerSpec::new("fm-esc-1-parent"),
        {
            let parent_hits = Rc::clone(&parent_hits);
            move || {
                *parent_hits.borrow_mut() += 1;
            }
        },
    );

    let outcome = dispatch_central_escape_event_for_test();
    assert!(outcome.consumed);
    assert_eq!(outcome.dismissed_layers, vec!["fm-esc-1-child".to_string()]);
    assert_eq!(*child_hits.borrow(), 1);
    assert_eq!(*parent_hits.borrow(), 0);

    // Case B: Parent registered before Child, still dismisses ONLY Child.
    reset_overlay_coordinator_for_test();
    ensure_active_overlay_layer("fm-esc-1b-parent");
    ensure_active_overlay_layer("fm-esc-1b-child");

    let parent_hits_b = Rc::new(RefCell::new(0usize));
    let child_hits_b = Rc::new(RefCell::new(0usize));

    register_overlay_escape_handler(
        "fm-esc-1b-parent",
        OverlayLayerSpec::new("fm-esc-1b-parent"),
        {
            let parent_hits_b = Rc::clone(&parent_hits_b);
            move || {
                *parent_hits_b.borrow_mut() += 1;
            }
        },
    );
    register_overlay_escape_handler(
        "fm-esc-1b-child",
        OverlayLayerSpec::new("fm-esc-1b-child").with_parent(Some("fm-esc-1b-parent")),
        {
            let child_hits_b = Rc::clone(&child_hits_b);
            move || {
                *child_hits_b.borrow_mut() += 1;
            }
        },
    );

    let outcome_b = dispatch_central_escape_event_for_test();
    assert!(outcome_b.consumed);
    assert_eq!(
        outcome_b.dismissed_layers,
        vec!["fm-esc-1b-child".to_string()]
    );
    assert_eq!(*child_hits_b.borrow(), 1);
    assert_eq!(*parent_hits_b.borrow(), 0);

    reset_overlay_coordinator_for_test();
}

#[derive(Clone, Props)]
struct NestedEscapeProps {
    parent_dismissed: Rc<RefCell<usize>>,
    child_dismissed: Rc<RefCell<usize>>,
    unregister_child_sync: bool,
}

impl PartialEq for NestedEscapeProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.parent_dismissed, &other.parent_dismissed)
            && Rc::ptr_eq(&self.child_dismissed, &other.child_dismissed)
            && self.unregister_child_sync == other.unregister_child_sync
    }
}

#[component]
fn NestedEscapeScenario(props: NestedEscapeProps) -> Element {
    let mut parent_open = use_signal(|| true);
    let mut child_open = use_signal(|| true);

    let parent_counter = Rc::clone(&props.parent_dismissed);
    let _parent = use_dismissable_layer(
        parent_open(),
        DismissConfig::new("fm-esc-nested-parent").with_modal(true),
        DismissCallbacks {
            on_dismiss: Some(EventHandler::new(move |evt: DismissEvent| {
                if matches!(evt, DismissEvent::Escape) {
                    *parent_counter.borrow_mut() += 1;
                    parent_open.set(false);
                }
            })),
            ..Default::default()
        },
    );

    let child_counter = Rc::clone(&props.child_dismissed);
    let unreg_sync = props.unregister_child_sync;
    let _child = use_dismissable_layer(
        child_open(),
        DismissConfig::new("fm-esc-nested-child"),
        DismissCallbacks {
            on_dismiss: Some(EventHandler::new(move |evt: DismissEvent| {
                if matches!(evt, DismissEvent::Escape) {
                    *child_counter.borrow_mut() += 1;
                    if unreg_sync {
                        unregister_active_overlay_layer("fm-esc-nested-child");
                    }
                    child_open.set(false);
                }
            })),
            ..Default::default()
        },
    );

    rsx! {}
}

#[test]
fn fm_esc_2_capture_phase_escape_consumption_blocks_same_turn_target_bubble_dismissal() {
    reset_overlay_coordinator_for_test();

    let parent_dismissed = Rc::new(RefCell::new(0usize));
    let child_dismissed = Rc::new(RefCell::new(0usize));

    let mut dom = VirtualDom::new_with_props(
        NestedEscapeScenario,
        NestedEscapeProps {
            parent_dismissed: Rc::clone(&parent_dismissed),
            child_dismissed: Rc::clone(&child_dismissed),
            unregister_child_sync: true,
        },
    );
    dom.rebuild_in_place();

    dom.in_scope(ScopeId::ROOT, || {
        assert!(!is_overlay_escape_consumed());
        assert_eq!(
            active_overlay_layers_snapshot(),
            vec![
                "fm-esc-nested-parent".to_string(),
                "fm-esc-nested-child".to_string()
            ]
        );

        // Capture-phase Escape dismisses Child (Combobox) and synchronously unregisters it.
        let outcome = dispatch_central_escape_event_for_test();
        assert!(outcome.consumed);
        assert_eq!(
            outcome.dismissed_layers,
            vec!["fm-esc-nested-child".to_string()]
        );
        assert_eq!(*child_dismissed.borrow(), 1);
        assert_eq!(*parent_dismissed.borrow(), 0);

        // Even though Parent (Dialog) is now topmost in the same synchronous turn,
        // `is_overlay_escape_consumed()` MUST remain `true` to block Target/Bubble `onkeydown`.
        assert!(is_topmost_overlay_layer("fm-esc-nested-parent"));
        assert!(is_overlay_escape_consumed());

        let mut bubble_dismissed_parent = false;
        if !is_overlay_escape_consumed() && is_topmost_overlay_layer("fm-esc-nested-parent") {
            bubble_dismissed_parent = true;
        }
        assert!(!bubble_dismissed_parent);
    });

    drop(dom);
    reset_overlay_coordinator_for_test();
}

#[test]
fn fm_esc_3_headless_vdom_drop_and_new_runtime_never_leak_stale_escape_consumption() {
    reset_overlay_coordinator_for_test();

    // 1. VirtualDom drops without any frame tick or async poll.
    let mut dom1 = VirtualDom::new(|| rsx! {});
    dom1.rebuild_in_place();
    dom1.in_scope(ScopeId::ROOT, || {
        mark_overlay_escape_consumed();
        assert!(is_overlay_escape_consumed());
    });
    drop(dom1);
    assert!(
        !is_overlay_escape_consumed(),
        "dropping VirtualDom without frame tick must invalidate Escape consumption"
    );

    // 2. Switching to a different active Runtime without dropping dom_a or ticking frames.
    let mut dom_a = VirtualDom::new(|| rsx! {});
    dom_a.rebuild_in_place();
    let mut dom_b = VirtualDom::new(|| rsx! {});
    dom_b.rebuild_in_place();

    dom_a.in_scope(ScopeId::ROOT, || {
        mark_overlay_escape_consumed();
        assert!(is_overlay_escape_consumed());
    });
    dom_b.in_scope(ScopeId::ROOT, || {
        assert!(
            !is_overlay_escape_consumed(),
            "new Runtime must never observe stale Escape consumption from a prior Runtime"
        );
    });

    drop(dom_b);
    drop(dom_a);
    reset_overlay_coordinator_for_test();
}

#[test]
fn fm_esc_4_back_to_back_escape_events_without_frame_ticks_dismiss_child_then_parent() {
    reset_overlay_coordinator_for_test();

    let parent_dismissed = Rc::new(RefCell::new(0usize));
    let child_dismissed = Rc::new(RefCell::new(0usize));

    let mut dom = VirtualDom::new_with_props(
        NestedEscapeScenario,
        NestedEscapeProps {
            parent_dismissed: Rc::clone(&parent_dismissed),
            child_dismissed: Rc::clone(&child_dismissed),
            unregister_child_sync: false,
        },
    );
    dom.rebuild_in_place();

    assert_eq!(
        active_overlay_layers_snapshot(),
        vec![
            "fm-esc-nested-parent".to_string(),
            "fm-esc-nested-child".to_string()
        ]
    );

    // Escape #1 without any frame tick -> dismisses Child only.
    let first = dispatch_central_escape_event_for_test();
    assert!(first.consumed);
    assert_eq!(
        first.dismissed_layers,
        vec!["fm-esc-nested-child".to_string()]
    );
    assert_eq!(*child_dismissed.borrow(), 1);
    assert_eq!(*parent_dismissed.borrow(), 0);

    // Re-render without ticking frames so Child unregisters on `active == false`.
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        active_overlay_layers_snapshot(),
        vec!["fm-esc-nested-parent".to_string()]
    );

    // Escape #2 immediately (still zero frame ticks) -> advances Escape epoch and dismisses Parent.
    let second = dispatch_central_escape_event_for_test();
    assert!(second.consumed);
    assert_eq!(
        second.dismissed_layers,
        vec!["fm-esc-nested-parent".to_string()]
    );
    assert_eq!(*child_dismissed.borrow(), 1);
    assert_eq!(*parent_dismissed.borrow(), 1);

    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(active_overlay_layers_snapshot().is_empty());

    drop(dom);
    reset_overlay_coordinator_for_test();
}

#[component]
fn ParentRemountProbe() -> Element {
    use_overlay_layer_registration("remount-parent", true);
    rsx! {}
}

#[test]
fn parent_remount_order_does_not_steal_topmost_escape_order_from_mounted_child() {
    reset_overlay_coordinator_for_test();

    let parent_hits = Rc::new(RefCell::new(0usize));
    let child_hits = Rc::new(RefCell::new(0usize));

    register_overlay_escape_handler("remount-parent", OverlayLayerSpec::new("remount-parent"), {
        let parent_hits = Rc::clone(&parent_hits);
        move || {
            *parent_hits.borrow_mut() += 1;
        }
    });
    register_overlay_escape_handler(
        "remount-child",
        OverlayLayerSpec::new("remount-child").with_parent(Some("remount-parent")),
        {
            let child_hits = Rc::clone(&child_hits);
            move || {
                *child_hits.borrow_mut() += 1;
            }
        },
    );

    assert_eq!(
        active_overlay_layers_snapshot(),
        vec!["remount-parent".to_string(), "remount-child".to_string()]
    );

    // Simulate parent remount via `ensure_active_overlay_layer`, `sync_overlay_layer_spec`,
    // and `use_overlay_layer_registration` inside a fresh VirtualDom render.
    ensure_active_overlay_layer("remount-parent");
    sync_overlay_layer_spec(OverlayLayerSpec::new("remount-parent").with_modal(true));
    let mut remount_dom = VirtualDom::new(ParentRemountProbe);
    remount_dom.rebuild_in_place();

    assert_eq!(
        active_overlay_layers_snapshot(),
        vec!["remount-parent".to_string(), "remount-child".to_string()],
        "parent remount must not steal topmost LIFO position from mounted child"
    );
    assert!(is_topmost_overlay_layer("remount-child"));
    assert!(!is_topmost_overlay_layer("remount-parent"));

    let outcome = dispatch_central_escape_event_for_test();
    assert_eq!(outcome.dismissed_layers, vec!["remount-child".to_string()]);
    assert_eq!(*child_hits.borrow(), 1);
    assert_eq!(*parent_hits.borrow(), 0);

    drop(remount_dom);
    reset_overlay_coordinator_for_test();
}

#[test]
fn sloppy_pointer_down_defer_otherwise_ignore_and_rename_layer_branch_merge() {
    use ui_sdk::kernel::ChangeSource;

    // 1. `Sloppy` outside `pointerdown` (`prevent_default()`) does not double-fire on trailing `click`.
    let mut sloppy_coord = OverlayCoordinator::new();
    sloppy_coord.open_or_promote(
        OverlayLayerSpec::new("sloppy-layer").with_outside_press_policy(OutsidePressPolicy::Sloppy),
    );
    let pd = sloppy_coord.handle_pointer_down(Some("outside-btn"));
    assert!(pd.consumed);
    assert!(!pd.suppressed);
    assert_eq!(pd.dismissed_layers, vec!["sloppy-layer".to_string()]);

    // Consumer prevented default so `sloppy-layer` stays open; trailing mouse `click` must not double-fire.
    let trailing_click =
        sloppy_coord.handle_outside_click(Some("outside-btn"), ChangeSource::Mouse);
    assert!(trailing_click.dismissed_layers.is_empty());
    assert!(trailing_click.consumed);
    assert!(trailing_click.suppressed);

    // 2. `DeferOtherwiseIgnore` skips child (`dismiss=false`) and walks ancestor (`bubbles=true`).
    let mut defer_coord = OverlayCoordinator::new();
    defer_coord.open_or_promote(
        OverlayLayerSpec::new("defer-parent")
            .with_escape_behavior(DismissBehavior::Close)
            .with_outside_press_behavior(DismissBehavior::Close)
            .with_outside_press_policy(OutsidePressPolicy::Sloppy),
    );
    defer_coord.open_or_promote(
        OverlayLayerSpec::new("defer-child")
            .with_parent(Some("defer-parent"))
            .with_modal(true)
            .with_escape_behavior(DismissBehavior::DeferOtherwiseIgnore)
            .with_outside_press_behavior(DismissBehavior::DeferOtherwiseIgnore),
    );

    let esc = defer_coord.handle_escape();
    assert!(esc.consumed);
    assert_eq!(esc.dismissed_layers, vec!["defer-parent".to_string()]);

    let out_pd = defer_coord.handle_pointer_down(Some("outside-btn"));
    assert!(out_pd.consumed);
    assert_eq!(out_pd.dismissed_layers, vec!["defer-parent".to_string()]);

    let out_click = defer_coord.handle_outside_click(Some("outside-btn"), ChangeSource::Mouse);
    assert!(out_click.dismissed_layers.is_empty());
    assert!(out_click.suppressed);

    // 3. `rename_layer` merges unique branches into existing target layer cleanly.
    let mut branch_coord = OverlayCoordinator::new();
    branch_coord.open_or_promote(OverlayLayerSpec::new("old-layer"));
    branch_coord.open_or_promote(OverlayLayerSpec::new("target-layer"));
    assert!(branch_coord.register_branch("old-layer", "branch-only-old"));
    assert!(branch_coord.register_branch("old-layer", "branch-shared"));
    assert!(branch_coord.register_branch("target-layer", "branch-shared"));
    assert!(branch_coord.register_branch("target-layer", "branch-only-target"));

    assert!(branch_coord.rename_layer("old-layer", "target-layer"));
    assert_eq!(
        branch_coord.active_layers_snapshot(),
        vec!["target-layer".to_string()]
    );
    assert!(branch_coord.contains_in_tree("target-layer", "branch-only-old"));
    assert!(branch_coord.contains_in_tree("target-layer", "branch-shared"));
    assert!(branch_coord.contains_in_tree("target-layer", "branch-only-target"));
    assert!(branch_coord.contains_path_in_tree(
        "target-layer",
        &["unrelated".to_string(), "branch-only-old".to_string()]
    ));
}

// ---------------------------------------------------------------------------
// P6.1 PortalTeleportReshieldContext Chaining & Bracket Failure-Mode Tests
// ---------------------------------------------------------------------------

#[derive(Clone, Props)]
struct ReshieldChainLeafProps {
    captured_ctx: Rc<RefCell<Option<super::focus::PortalTeleportReshieldContext>>>,
}

impl PartialEq for ReshieldChainLeafProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.captured_ctx, &other.captured_ctx)
    }
}

#[component]
fn ReshieldChainLeaf(props: ReshieldChainLeafProps) -> Element {
    let ctx = try_use_context::<super::focus::PortalTeleportReshieldContext>();
    *props.captured_ctx.borrow_mut() = ctx;
    rsx! {}
}

#[derive(Clone, Props)]
struct ReshieldChainScenarioProps {
    recorded_handles: Rc<RefCell<Vec<ModalLayerHandle>>>,
    captured_ctx: Rc<RefCell<Option<super::focus::PortalTeleportReshieldContext>>>,
    outer_keep_ids: Vec<String>,
    inner_keep_ids: Vec<String>,
}

impl PartialEq for ReshieldChainScenarioProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.recorded_handles, &other.recorded_handles)
            && Rc::ptr_eq(&self.captured_ctx, &other.captured_ctx)
            && self.outer_keep_ids == other.outer_keep_ids
            && self.inner_keep_ids == other.inner_keep_ids
    }
}

#[component]
fn ReshieldChainInnerModal(props: ReshieldChainScenarioProps) -> Element {
    let inner = use_modal_layer(
        true,
        ModalLayerConfig {
            lock_id: "fm-p6-inner".to_string(),
            keep_ids: props.inner_keep_ids.clone(),
            shield_policy: ModalShieldPolicy::InertAndAriaHidden,
            prevent_scroll: false,
            prevent_body_pointer_events: false,
            restore_delay: None,
        },
    );
    {
        let mut rec = props.recorded_handles.borrow_mut();
        if !rec.contains(&inner) {
            rec.push(inner);
        }
    }
    rsx! {
        ReshieldChainLeaf { captured_ctx: Rc::clone(&props.captured_ctx) }
    }
}

#[component]
fn ReshieldChainIntermediateNonShielding(props: ReshieldChainScenarioProps) -> Element {
    let mid = use_modal_layer(
        false,
        ModalLayerConfig {
            lock_id: "fm-p6-mid".to_string(),
            keep_ids: vec!["fm-p6-mid-content".to_string()],
            shield_policy: ModalShieldPolicy::None,
            prevent_scroll: false,
            prevent_body_pointer_events: false,
            restore_delay: None,
        },
    );
    {
        let mut rec = props.recorded_handles.borrow_mut();
        if !rec.contains(&mid) {
            rec.push(mid);
        }
    }
    rsx! {
        ReshieldChainInnerModal {
            recorded_handles: Rc::clone(&props.recorded_handles),
            captured_ctx: Rc::clone(&props.captured_ctx),
            outer_keep_ids: props.outer_keep_ids.clone(),
            inner_keep_ids: props.inner_keep_ids.clone(),
        }
    }
}

#[component]
fn ReshieldChainOuterModal(props: ReshieldChainScenarioProps) -> Element {
    let outer = use_modal_layer(
        true,
        ModalLayerConfig {
            lock_id: "fm-p6-outer".to_string(),
            keep_ids: props.outer_keep_ids.clone(),
            shield_policy: ModalShieldPolicy::InertAndAriaHidden,
            prevent_scroll: false,
            prevent_body_pointer_events: false,
            restore_delay: None,
        },
    );
    {
        let mut rec = props.recorded_handles.borrow_mut();
        if !rec.contains(&outer) {
            rec.push(outer);
        }
    }
    rsx! {
        ReshieldChainIntermediateNonShielding {
            recorded_handles: Rc::clone(&props.recorded_handles),
            captured_ctx: Rc::clone(&props.captured_ctx),
            outer_keep_ids: props.outer_keep_ids.clone(),
            inner_keep_ids: props.inner_keep_ids.clone(),
        }
    }
}

#[test]
fn fm_p6_portal_teleport_reshield_context_chains_across_non_shielding_and_nested_modals() {
    let recorded_handles = Rc::new(RefCell::new(Vec::new()));
    let captured_ctx = Rc::new(RefCell::new(None));

    let mut dom = VirtualDom::new_with_props(
        ReshieldChainOuterModal,
        ReshieldChainScenarioProps {
            recorded_handles: Rc::clone(&recorded_handles),
            captured_ctx: Rc::clone(&captured_ctx),
            outer_keep_ids: vec!["fm-p6-outer-content".to_string()],
            inner_keep_ids: vec!["fm-p6-inner-content".to_string()],
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let handles = recorded_handles.borrow().clone();
    assert_eq!(
        handles.len(),
        3,
        "expected outer, non-shielding intermediate, and inner modal handles"
    );

    let ctx = captured_ctx
        .borrow()
        .clone()
        .expect("leaf must observe chained PortalTeleportReshieldContext");
    assert!(
        ctx.0.as_slice() == handles.as_slice(),
        "PortalTeleportReshieldContext must preserve outer-to-inner chain without shadowing"
    );

    // Bracket release/reshield while mounted must succeed cleanly.
    ctx.release_all_sync();
    ctx.reshield_all_sync();

    // After dropping VirtualDom (marking `alive = false` and dropping handles),
    // release_all_sync / reshield_all_sync must remain panic-free no-ops.
    drop(dom);
    ctx.release_all_sync();
    ctx.reshield_all_sync();
}

#[cfg(feature = "native")]
#[test]
fn fm_p6_native_reshield_bracket_reparent_zero_refcount_leaks_and_dropped_ancestor_safety() {
    use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
    use oxidase::dom::Document;

    let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
    let attr = |name: &'static str, val: &str| Attribute {
        name: QualName::new(None, ns!(), LocalName::from(name)),
        value: val.to_string(),
    };

    let base_doc = Rc::new(RefCell::new(BaseDocument::new(DocumentConfig::default())));
    let (ext_id, inner_portal_id, inner_content_id) = {
        let mut base = base_doc.borrow_mut();
        let root_id = base.root_node().id;
        let mut mutator = base.mutate();
        let html = mutator.create_element(qname("html"), vec![]);
        let body = mutator.create_element(qname("body"), vec![]);
        let external = mutator.create_element(qname("div"), vec![attr("id", "p6-ext-sibling")]);
        let outer_content =
            mutator.create_element(qname("div"), vec![attr("id", "p6-outer-content")]);
        let inner_portal =
            mutator.create_element(qname("div"), vec![attr("id", "p6-inner-portal")]);
        let inner_content =
            mutator.create_element(qname("div"), vec![attr("id", "p6-inner-content")]);
        mutator.append_children(inner_portal, &[inner_content]);
        mutator.append_children(outer_content, &[inner_portal]);
        mutator.append_children(body, &[external, outer_content]);
        mutator.append_children(html, &[body]);
        mutator.append_children(root_id, &[html]);
        (external, inner_portal, inner_content)
    };

    let doc = Document::from_base(base_doc.clone());
    Document::with_current(doc, || {
        let recorded_handles = Rc::new(RefCell::new(Vec::new()));
        let captured_ctx = Rc::new(RefCell::new(None));

        let mut dom = VirtualDom::new_with_props(
            ReshieldChainOuterModal,
            ReshieldChainScenarioProps {
                recorded_handles: Rc::clone(&recorded_handles),
                captured_ctx: Rc::clone(&captured_ctx),
                outer_keep_ids: vec![
                    "p6-outer-content".to_string(),
                    "p6-inner-portal".to_string(),
                ],
                inner_keep_ids: vec![
                    "p6-inner-content".to_string(),
                    "p6-inner-portal".to_string(),
                ],
            },
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        let ctx = captured_ctx
            .borrow()
            .clone()
            .expect("leaf must observe chained PortalTeleportReshieldContext");
        assert_eq!(ctx.0.len(), 3);

        // Before teleport bracket: external sibling is shielded by outer + inner modals.
        {
            let base = base_doc.borrow();
            let ext = base.get_node(ext_id).unwrap();
            assert_eq!(ext.attr("aria-hidden".into()), Some("true"));
            assert!(ext.attr("inert".into()).is_some());
        }

        // Step 1: LIFO release clears both shield guards with zero ref-count leak.
        ctx.release_all_sync();
        {
            let base = base_doc.borrow();
            let ext = base.get_node(ext_id).unwrap();
            assert_eq!(ext.attr("aria-hidden".into()), None);
            assert_eq!(ext.attr("inert".into()), None);
        }

        // Step 2: Reparent inner portal to <body> via real portal teleport.
        crate::foundation::browser::teleport_element_to_host("p6-inner-portal", None);

        // Step 3: Outer-to-inner reshield re-applies shielding to external sibling
        // while keeping the teleported inner portal and content unshielded.
        ctx.reshield_all_sync();
        {
            let base = base_doc.borrow();
            let ext = base.get_node(ext_id).unwrap();
            assert_eq!(ext.attr("aria-hidden".into()), Some("true"));
            assert!(ext.attr("inert".into()).is_some());

            let portal = base.get_node(inner_portal_id).unwrap();
            assert_eq!(portal.attr("aria-hidden".into()), None);
            assert_eq!(portal.attr("inert".into()), None);

            let content = base.get_node(inner_content_id).unwrap();
            assert_eq!(content.attr("aria-hidden".into()), None);
            assert_eq!(content.attr("inert".into()), None);
        }

        // Step 4: Dropping the VirtualDom releases all shields cleanly (zero ref-count leaks)
        // and sets `alive = false` on every handle; subsequent reshield_all_sync must be a no-op.
        drop(dom);
        {
            let base = base_doc.borrow();
            let ext = base.get_node(ext_id).unwrap();
            assert_eq!(ext.attr("aria-hidden".into()), None);
            assert_eq!(ext.attr("inert".into()), None);
        }

        ctx.release_all_sync();
        ctx.reshield_all_sync();
        {
            let base = base_doc.borrow();
            let ext = base.get_node(ext_id).unwrap();
            assert_eq!(
                ext.attr("aria-hidden".into()),
                None,
                "dropped handles (`alive == false`) must never re-apply aria-hidden"
            );
            assert_eq!(
                ext.attr("inert".into()),
                None,
                "dropped handles (`alive == false`) must never re-apply inert"
            );
        }
    });
}

#[cfg(feature = "native")]
#[test]
fn modal_layer_with_scroll_lock_holds_scroll_during_exit_and_clears_pointer_events_and_shield() {
    use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
    use oxidase::dom::Document;

    #[derive(Clone, Props)]
    struct SplitScrollLockProps {
        state_out: Rc<RefCell<Option<Signal<(bool, bool)>>>>,
        lock_id: String,
        keep_ids: Vec<String>,
    }

    impl PartialEq for SplitScrollLockProps {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.state_out, &other.state_out)
                && self.lock_id == other.lock_id
                && self.keep_ids == other.keep_ids
        }
    }

    #[component]
    fn SplitScrollLockHost(props: SplitScrollLockProps) -> Element {
        let state = use_signal(|| (true, true));
        *props.state_out.borrow_mut() = Some(state);
        let (active, scroll_lock_active) = *state.read();
        let _handle = super::focus::use_modal_layer_with_scroll_lock(
            active,
            scroll_lock_active,
            ModalLayerConfig {
                lock_id: props.lock_id.clone(),
                keep_ids: props.keep_ids.clone(),
                shield_policy: ModalShieldPolicy::InertAndAriaHidden,
                prevent_scroll: true,
                prevent_body_pointer_events: true,
                restore_delay: None,
            },
        );
        rsx! { div {} }
    }

    let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
    let attr = |name: &'static str, val: &str| Attribute {
        name: QualName::new(None, ns!(), LocalName::from(name)),
        value: val.to_string(),
    };

    let base_doc = Rc::new(RefCell::new(BaseDocument::new(DocumentConfig::default())));
    let (body_id, ext_id) = {
        let mut base = base_doc.borrow_mut();
        let root_id = base.root_node().id;
        let mut mutator = base.mutate();
        let html = mutator.create_element(qname("html"), vec![]);
        let body = mutator.create_element(qname("body"), vec![]);
        let external = mutator.create_element(qname("div"), vec![attr("id", "s2-ext-sibling")]);
        let content = mutator.create_element(qname("div"), vec![attr("id", "s2-modal-content")]);
        mutator.append_children(body, &[external, content]);
        mutator.append_children(html, &[body]);
        mutator.append_children(root_id, &[html]);
        (body, external)
    };

    let doc = Document::from_base(base_doc.clone());
    Document::with_current(doc, || {
        let state_out = Rc::new(RefCell::new(None));
        // Phase 1: Open -> shield + pointer lock + scroll lock all active.
        let mut dom = VirtualDom::new_with_props(
            SplitScrollLockHost,
            SplitScrollLockProps {
                state_out: Rc::clone(&state_out),
                lock_id: "s2-unit-lock".to_string(),
                keep_ids: vec!["s2-modal-content".to_string()],
            },
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let mut state_sig = state_out.borrow().expect("state signal captured");

        assert!(oxidase::dom::is_scroll_locked());
        assert!(oxidase::dom::is_body_pointer_events_locked());
        assert!(super::dismiss::is_modal_pointer_lock_active());
        {
            let base = base_doc.borrow();
            let ext = base.get_node(ext_id).unwrap();
            assert_eq!(ext.attr("aria-hidden".into()), Some("true"));
            assert!(ext.attr("inert".into()).is_some());
            let body_style = base
                .get_node(body_id)
                .unwrap()
                .attr("style".into())
                .unwrap_or_default();
            assert!(body_style.contains("overflow: hidden"));
            assert!(body_style.contains("pointer-events: none"));
        }

        let flush = |dom: &mut VirtualDom| {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        };

        // Phase 2: Exiting (`active: false`, `scroll_lock_active: true`) ->
        // inert shield, render-time pointer lock, and body pointer-events clear immediately,
        // while overflow: hidden scroll lock stays held.
        dom.in_scope(ScopeId::ROOT, || state_sig.set((false, true)));
        flush(&mut dom);

        assert!(
            oxidase::dom::is_scroll_locked(),
            "scroll lock must remain held while scroll_lock_active is true"
        );
        assert!(
            !oxidase::dom::is_body_pointer_events_locked(),
            "body pointer-events lock must clear synchronously when active becomes false"
        );
        assert!(
            !super::dismiss::is_modal_pointer_lock_active(),
            "render-time modal pointer lock must clear synchronously when active becomes false"
        );
        {
            let base = base_doc.borrow();
            let ext = base.get_node(ext_id).unwrap();
            assert_eq!(ext.attr("aria-hidden".into()), None);
            assert_eq!(ext.attr("inert".into()), None);
            let body_style = base
                .get_node(body_id)
                .unwrap()
                .attr("style".into())
                .unwrap_or_default();
            assert!(
                body_style.contains("overflow: hidden"),
                "overflow: hidden must remain held during exit, got: {body_style}"
            );
            assert!(
                !body_style.contains("pointer-events: none"),
                "pointer-events: none must clear during exit, got: {body_style}"
            );
        }

        // Phase 3: Unmounted (`active: false`, `scroll_lock_active: false`) ->
        // scroll lock releases cleanly.
        dom.in_scope(ScopeId::ROOT, || state_sig.set((false, false)));
        flush(&mut dom);

        assert!(
            !oxidase::dom::is_scroll_locked(),
            "scroll lock must release when scroll_lock_active becomes false"
        );
        {
            let base = base_doc.borrow();
            let body_style = base
                .get_node(body_id)
                .unwrap()
                .attr("style".into())
                .unwrap_or_default();
            assert!(
                !body_style.contains("overflow: hidden"),
                "overflow: hidden must clear after scroll_lock_active becomes false, got: {body_style}"
            );
        }

        // Phase 4: Mid-exit unmount (`use_drop`) releases scroll lock without leaking.
        dom.in_scope(ScopeId::ROOT, || state_sig.set((true, true)));
        flush(&mut dom);
        dom.in_scope(ScopeId::ROOT, || state_sig.set((false, true)));
        flush(&mut dom);
        assert!(oxidase::dom::is_scroll_locked());

        drop(dom);
        assert!(
            !oxidase::dom::is_scroll_locked(),
            "dropping modal layer mid-exit must release scroll lock cleanly"
        );
        {
            let base = base_doc.borrow();
            let body_style = base
                .get_node(body_id)
                .unwrap()
                .attr("style".into())
                .unwrap_or_default();
            assert!(
                !body_style.contains("overflow: hidden"),
                "dropping modal layer mid-exit must clear overflow: hidden, got: {body_style}"
            );
        }
    });
}

#[test]
fn presence_finish_enter_frame_syncs_controller_and_signal_to_idle() {
    use super::{PresenceHandle, TransitionStatus, use_presence};

    #[derive(Props, Clone)]
    struct PresenceSyncProps {
        open_out: Rc<RefCell<Option<Signal<bool>>>>,
        handle_out: Rc<RefCell<Option<PresenceHandle>>>,
    }

    impl PartialEq for PresenceSyncProps {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.open_out, &other.open_out)
                && Rc::ptr_eq(&self.handle_out, &other.handle_out)
        }
    }

    #[component]
    fn PresenceSyncHost(props: PresenceSyncProps) -> Element {
        let open = use_signal(|| false);
        *props.open_out.borrow_mut() = Some(open);
        let presence = use_presence(open(), "presence-sync-el", true, None);
        *props.handle_out.borrow_mut() = Some(presence);
        rsx! { div {} }
    }

    let open_out = Rc::new(RefCell::new(None));
    let handle_out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        PresenceSyncHost,
        PresenceSyncProps {
            open_out: Rc::clone(&open_out),
            handle_out: Rc::clone(&handle_out),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let mut open_sig = open_out.borrow().expect("open signal captured");
    dom.in_scope(ScopeId::ROOT, || open_sig.set(true));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let handle = handle_out.borrow().expect("presence handle captured");
    // Whether `schedule_starting_frame` fell back synchronously (`Err(_)`) or is awaiting rAF,
    // calling `finish_enter_frame_for_test()` promotes both signal and controller to `Idle`.
    if handle.transition_status() == TransitionStatus::Starting {
        assert_eq!(
            handle.controller_transition_status(),
            TransitionStatus::Starting
        );
        dom.in_scope(ScopeId::ROOT, || handle.finish_enter_frame_for_test());
    }
    assert_eq!(handle.transition_status(), TransitionStatus::Idle);
    assert_eq!(
        handle.controller_transition_status(),
        TransitionStatus::Idle,
        "PresenceController transition_status must stay synchronized with DOM Idle status"
    );
}

#[cfg(feature = "native")]
#[test]
fn focus_scope_mark_trigger_open_restores_trigger_and_handles_expiry_and_prevent_default() {
    use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
    use oxidase::dom::Document;

    use super::{FocusScopeConfig, FocusScopeHandle, use_focus_scope};
    use crate::foundation::shared::CloseAutoFocusEvent;

    #[derive(Props, Clone)]
    struct FocusTriggerTestProps {
        state_out: Rc<RefCell<Option<Signal<(bool, bool, Option<String>)>>>>,
        handle_out: Rc<RefCell<Option<FocusScopeHandle>>>,
    }

    impl PartialEq for FocusTriggerTestProps {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.state_out, &other.state_out)
                && Rc::ptr_eq(&self.handle_out, &other.handle_out)
        }
    }

    #[component]
    fn FocusTriggerTestHost(props: FocusTriggerTestProps) -> Element {
        // (active, prevent_close_auto_focus, restore_target_id)
        let state = use_signal(|| (false, false, Some("fs-trigger".to_string())));
        *props.state_out.borrow_mut() = Some(state);
        let (active, prevent_close, restore_target_id) = state();
        let mut cfg = FocusScopeConfig::new("fs-content");
        cfg.restore_target_id = restore_target_id;
        cfg.auto_focus_on_open = false;
        cfg.restore_focus_on_close = true;

        let on_close = if prevent_close {
            Some(EventHandler::new(move |evt: CloseAutoFocusEvent| {
                evt.prevent_default();
            }))
        } else {
            None
        };

        let handle = use_focus_scope(active, cfg, None, on_close);
        *props.handle_out.borrow_mut() = Some(handle);
        rsx! { div {} }
    }

    let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
    let attr = |name: &'static str, val: &str| Attribute {
        name: QualName::new(None, ns!(), LocalName::from(name)),
        value: val.to_string(),
    };

    let base_doc = Rc::new(RefCell::new(BaseDocument::new(DocumentConfig::default())));
    {
        let mut base = base_doc.borrow_mut();
        let root_id = base.root_node().id;
        let mut mutator = base.mutate();
        let html = mutator.create_element(qname("html"), vec![]);
        let body = mutator.create_element(qname("body"), vec![]);
        let other_btn = mutator.create_element(
            qname("button"),
            vec![
                attr("id", "fs-other"),
                attr("tabindex", "0"),
                attr("style", "width: 80px; height: 32px; display: block;"),
            ],
        );
        let trigger_btn = mutator.create_element(
            qname("button"),
            vec![
                attr("id", "fs-trigger"),
                attr("tabindex", "0"),
                attr("style", "width: 80px; height: 32px; display: block;"),
            ],
        );
        let content_box = mutator.create_element(
            qname("div"),
            vec![
                attr("id", "fs-content"),
                attr("tabindex", "-1"),
                attr("style", "width: 120px; height: 60px; display: block;"),
            ],
        );
        mutator.append_children(body, &[other_btn, trigger_btn, content_box]);
        mutator.append_children(html, &[body]);
        mutator.append_children(root_id, &[html]);
    }

    let doc = Document::from_base(base_doc);
    doc.resolve(0.0);
    Document::with_current(doc.clone(), || {
        let state_out = Rc::new(RefCell::new(None));
        let handle_out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(
            FocusTriggerTestHost,
            FocusTriggerTestProps {
                state_out: Rc::clone(&state_out),
                handle_out: Rc::clone(&handle_out),
            },
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let mut state_sig = state_out.borrow().expect("state signal captured");
        let handle = handle_out.borrow().expect("focus scope handle captured");

        let flush = |dom: &mut VirtualDom| {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        };
        let poll_once = |dom: &mut VirtualDom| {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut fut = std::pin::pin!(dom.wait_for_work());
            let _ = std::future::Future::poll(fut.as_mut(), &mut cx);
        };
        let pump_frame = |dom: &mut VirtualDom| {
            poll_once(dom);
            oxidase::frame::tick(std::time::Duration::from_millis(16));
            poll_once(dom);
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        };
        let focus_id = |id: &str| {
            crate::foundation::browser::focus_element_sync_or_defer(
                id,
                crate::foundation::browser::FocusOptions::new(true),
            );
        };
        let active_id = || {
            doc.active_element()
                .and_then(|el| el.id())
                .unwrap_or_default()
        };

        // (a) `mark_trigger_open()` when another element (`fs-other`) held focus:
        // sets `opened_without_trigger == false` and restores focus to `fs-trigger` on close.
        focus_id("fs-other");
        assert_eq!(active_id(), "fs-other");

        dom.in_scope(ScopeId::ROOT, || {
            handle.mark_trigger_open();
            assert!(handle.pending_trigger_open_for_test());
            state_sig.set((true, false, Some("fs-trigger".to_string())));
        });
        flush(&mut dom);

        assert!(!handle.pending_trigger_open_for_test());
        assert!(
            !handle.opened_without_trigger_for_test(),
            "mark_trigger_open() must set opened_without_trigger = false"
        );

        focus_id("fs-content");
        assert_eq!(active_id(), "fs-content");
        dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus(true);
            state_sig.set((false, false, Some("fs-trigger".to_string())));
        });
        flush(&mut dom);
        pump_frame(&mut dom);
        assert_eq!(
            active_id(),
            "fs-trigger",
            "close after mark_trigger_open() must restore focus to trigger"
        );

        // (b) Rejected/unconsumed `mark_trigger_open()` expires cleanly after 1 frame
        // (even without a re-render) so a subsequent programmatic open restores `fs-other` (`before`).
        focus_id("fs-other");
        assert_eq!(active_id(), "fs-other");

        dom.in_scope(ScopeId::ROOT, || {
            handle.mark_trigger_open();
            assert!(handle.pending_trigger_open_for_test());
        });
        pump_frame(&mut dom);
        assert!(
            !handle.pending_trigger_open_for_test(),
            "unconsumed mark_trigger_open() must expire cleanly after one animation frame"
        );

        // Also verify `set_restore_target(None)` clears a pending mark immediately.
        dom.in_scope(ScopeId::ROOT, || {
            handle.mark_trigger_open();
            assert!(handle.pending_trigger_open_for_test());
            handle.set_restore_target(None);
            assert!(!handle.pending_trigger_open_for_test());
        });

        // Now perform a true programmatic open (without `mark_trigger_open()`).
        dom.in_scope(ScopeId::ROOT, || {
            state_sig.set((true, false, Some("fs-trigger".to_string())));
        });
        flush(&mut dom);
        assert!(
            handle.opened_without_trigger_for_test(),
            "programmatic open while another element holds focus must set opened_without_trigger = true"
        );

        focus_id("fs-content");
        dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus(false);
            state_sig.set((false, false, Some("fs-trigger".to_string())));
        });
        flush(&mut dom);
        pump_frame(&mut dom);
        assert_eq!(
            active_id(),
            "fs-other",
            "programmatic open must restore focus to `before` (fs-other)"
        );

        // (c) `on_close_auto_focus` `prevent_default()` still suppresses auto-focus restoration.
        focus_id("fs-other");
        dom.in_scope(ScopeId::ROOT, || {
            handle.mark_trigger_open();
            state_sig.set((true, true, Some("fs-trigger".to_string())));
        });
        flush(&mut dom);
        assert!(!handle.opened_without_trigger_for_test());

        focus_id("fs-content");
        dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus(false);
            state_sig.set((false, true, Some("fs-trigger".to_string())));
        });
        flush(&mut dom);
        pump_frame(&mut dom);
        assert_eq!(
            active_id(),
            "fs-content",
            "on_close_auto_focus prevent_default() must suppress trigger restoration"
        );

        // (d) Unmounted trigger falls back to `before` even when `mark_trigger_open()` was called.
        focus_id("fs-other");
        dom.in_scope(ScopeId::ROOT, || {
            handle.mark_trigger_open();
            state_sig.set((true, false, Some("fs-missing-trigger".to_string())));
        });
        flush(&mut dom);
        focus_id("fs-content");
        dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus(false);
            state_sig.set((false, false, Some("fs-missing-trigger".to_string())));
        });
        flush(&mut dom);
        pump_frame(&mut dom);
        assert_eq!(
            active_id(),
            "fs-other",
            "unmounted trigger must fall back to `before` (fs-other)"
        );
    });
}

#[cfg(feature = "native")]
#[test]
fn focus_scope_close_gen_and_later_mode_behavior() {
    use super::focus::{FocusReturnMode, FocusScopeConfig, FocusScopeHandle, use_focus_scope};
    use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
    use oxidase::dom::Document;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Props, Clone)]
    struct LaterModeTestProps {
        state_out: Rc<RefCell<Option<Signal<bool>>>>,
        handle_out: Rc<RefCell<Option<FocusScopeHandle>>>,
    }
    impl PartialEq for LaterModeTestProps {
        fn eq(&self, _: &Self) -> bool {
            true
        }
    }

    #[component]
    fn LaterModeTestHost(props: LaterModeTestProps) -> Element {
        let active = use_signal(|| false);
        *props.state_out.borrow_mut() = Some(active);

        let mut cfg = FocusScopeConfig::new("fs-later-content");
        cfg.restore_target_id = Some("fs-later-trigger".to_string());
        let handle = use_focus_scope(active(), cfg, None, None);
        *props.handle_out.borrow_mut() = Some(handle);
        rsx! { div {} }
    }

    let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
    let attr = |name: &'static str, val: &str| Attribute {
        name: QualName::new(None, ns!(), LocalName::from(name)),
        value: val.to_string(),
    };

    let base_doc = Rc::new(RefCell::new(BaseDocument::new(DocumentConfig::default())));
    {
        let mut base = base_doc.borrow_mut();
        let root_id = base.root_node().id;
        let mut mutator = base.mutate();
        let html = mutator.create_element(qname("html"), vec![]);
        let body = mutator.create_element(qname("body"), vec![]);
        let outside_btn = mutator.create_element(
            qname("button"),
            vec![
                attr("id", "fs-later-outside"),
                attr("tabindex", "0"),
                attr("style", "width: 80px; height: 32px; display: block;"),
            ],
        );
        let trigger_btn = mutator.create_element(
            qname("button"),
            vec![
                attr("id", "fs-later-trigger"),
                attr("tabindex", "0"),
                attr("style", "width: 80px; height: 32px; display: block;"),
            ],
        );
        let content_box = mutator.create_element(
            qname("div"),
            vec![
                attr("id", "fs-later-content"),
                attr("tabindex", "-1"),
                attr("style", "width: 120px; height: 60px; display: block;"),
            ],
        );
        mutator.append_children(body, &[outside_btn, trigger_btn, content_box]);
        mutator.append_children(html, &[body]);
        mutator.append_children(root_id, &[html]);
    }

    let doc = Document::from_base(base_doc);
    doc.resolve(0.0);
    Document::with_current(doc.clone(), || {
        let state_out = Rc::new(RefCell::new(None));
        let handle_out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(
            LaterModeTestHost,
            LaterModeTestProps {
                state_out: Rc::clone(&state_out),
                handle_out: Rc::clone(&handle_out),
            },
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let mut active_sig = state_out.borrow().expect("state signal captured");
        let handle = handle_out.borrow().expect("focus scope handle captured");

        let flush = |dom: &mut VirtualDom| {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        };
        let poll_once = |dom: &mut VirtualDom| {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut fut = std::pin::pin!(dom.wait_for_work());
            let _ = std::future::Future::poll(fut.as_mut(), &mut cx);
        };
        let pump_frame = |dom: &mut VirtualDom| {
            poll_once(dom);
            oxidase::frame::tick(std::time::Duration::from_millis(16));
            poll_once(dom);
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        };
        let focus_id = |id: &str| {
            crate::foundation::browser::focus_element_sync_or_defer(
                id,
                crate::foundation::browser::FocusOptions::new(true),
            );
        };
        let active_id = || {
            doc.active_element()
                .and_then(|el| el.id())
                .unwrap_or_default()
        };

        // (a) Pre-flush `FocusReturnMode::Later` close (Select-style) does NOT self-invalidate
        // when the `!is_active && prev_active` effect runs during flush.
        focus_id("fs-later-trigger");
        dom.in_scope(ScopeId::ROOT, || {
            handle.mark_trigger_open();
            active_sig.set(true);
        });
        flush(&mut dom);
        focus_id("fs-later-content");
        assert_eq!(active_id(), "fs-later-content");

        let gen_after_close = dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus_with_mode(true, FocusReturnMode::Later);
            let g = handle.close_gen_for_test();
            active_sig.set(false);
            g
        });
        flush(&mut dom);
        assert_eq!(
            handle.close_gen_for_test(),
            gen_after_close,
            "!is_active && prev_active transition must NOT bump close_gen"
        );
        // Before next frame, deferred restoration has not run yet.
        assert_eq!(active_id(), "fs-later-content");
        pump_frame(&mut dom);
        assert_eq!(
            active_id(),
            "fs-later-trigger",
            "FocusReturnMode::Later must restore trigger focus after next_frame() even after !is_active flush"
        );

        // (b) Re-opening before next_frame() bumps close_gen and cancels deferred close-focus.
        dom.in_scope(ScopeId::ROOT, || {
            handle.mark_trigger_open();
            active_sig.set(true);
        });
        flush(&mut dom);
        focus_id("fs-later-content");

        let gen_before_reopen = dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus_with_mode(true, FocusReturnMode::Later);
            let g = handle.close_gen_for_test();
            active_sig.set(false);
            g
        });
        flush(&mut dom);
        dom.in_scope(ScopeId::ROOT, || {
            active_sig.set(true);
        });
        flush(&mut dom);
        assert_ne!(
            handle.close_gen_for_test(),
            gen_before_reopen,
            "re-open transition (is_active && !prev_active) must bump close_gen"
        );
        focus_id("fs-later-content");
        pump_frame(&mut dom);
        assert_eq!(
            active_id(),
            "fs-later-content",
            "deferred close-focus must abort when overlay re-opened before next_frame()"
        );

        // (c) Under FocusReturnMode::Later, if focus moves to a focusable outside control
        // before next_frame() (e.g. browser mousedown), outside focus is preserved.
        dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus_with_mode(true, FocusReturnMode::Later);
            active_sig.set(false);
        });
        flush(&mut dom);
        focus_id("fs-later-outside");
        assert_eq!(active_id(), "fs-later-outside");
        pump_frame(&mut dom);
        assert_eq!(
            active_id(),
            "fs-later-outside",
            "FocusReturnMode::Later must preserve focusable outside target on settled activeElement"
        );
    });
}

#[cfg(feature = "native")]
#[test]
fn focus_scope_active_trigger_switch_syncs_restore_target_and_preserves_programmatic_open() {
    use super::focus::{FocusScopeConfig, FocusScopeHandle, use_focus_scope};
    use blitz_dom::{Attribute, BaseDocument, DocumentConfig, LocalName, QualName, ns};
    use oxidase::dom::Document;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Props, Clone)]
    struct SwitchTestProps {
        active_out: Rc<RefCell<Option<Signal<bool>>>>,
        target_out: Rc<RefCell<Option<Signal<Option<String>>>>>,
        handle_out: Rc<RefCell<Option<FocusScopeHandle>>>,
    }
    impl PartialEq for SwitchTestProps {
        fn eq(&self, _: &Self) -> bool {
            true
        }
    }

    #[component]
    fn SwitchTestHost(props: SwitchTestProps) -> Element {
        let active = use_signal(|| false);
        let target = use_signal(|| Some("fs-sw-t1".to_string()));
        *props.active_out.borrow_mut() = Some(active);
        *props.target_out.borrow_mut() = Some(target);

        let mut cfg = FocusScopeConfig::new("fs-sw-content");
        cfg.restore_target_id = target();
        let handle = use_focus_scope(active(), cfg, None, None);
        *props.handle_out.borrow_mut() = Some(handle);
        rsx! { div {} }
    }

    let qname = |tag: &'static str| QualName::new(None, ns!(html), LocalName::from(tag));
    let attr = |name: &'static str, val: &str| Attribute {
        name: QualName::new(None, ns!(), LocalName::from(name)),
        value: val.to_string(),
    };

    let base_doc = Rc::new(RefCell::new(BaseDocument::new(DocumentConfig::default())));
    {
        let mut base = base_doc.borrow_mut();
        let root_id = base.root_node().id;
        let mut mutator = base.mutate();
        let html = mutator.create_element(qname("html"), vec![]);
        let body = mutator.create_element(qname("body"), vec![]);
        let ext_btn = mutator.create_element(
            qname("button"),
            vec![
                attr("id", "fs-sw-ext"),
                attr("tabindex", "0"),
                attr("style", "width: 80px; height: 32px; display: block;"),
            ],
        );
        let t1_btn = mutator.create_element(
            qname("button"),
            vec![
                attr("id", "fs-sw-t1"),
                attr("tabindex", "0"),
                attr("style", "width: 80px; height: 32px; display: block;"),
            ],
        );
        let t2_btn = mutator.create_element(
            qname("button"),
            vec![
                attr("id", "fs-sw-t2"),
                attr("tabindex", "0"),
                attr("style", "width: 80px; height: 32px; display: block;"),
            ],
        );
        let content_box = mutator.create_element(
            qname("div"),
            vec![
                attr("id", "fs-sw-content"),
                attr("tabindex", "-1"),
                attr("style", "width: 120px; height: 60px; display: block;"),
            ],
        );
        mutator.append_children(body, &[ext_btn, t1_btn, t2_btn, content_box]);
        mutator.append_children(html, &[body]);
        mutator.append_children(root_id, &[html]);
    }

    let doc = Document::from_base(base_doc);
    doc.resolve(0.0);
    Document::with_current(doc.clone(), || {
        let active_out = Rc::new(RefCell::new(None));
        let target_out = Rc::new(RefCell::new(None));
        let handle_out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(
            SwitchTestHost,
            SwitchTestProps {
                active_out: Rc::clone(&active_out),
                target_out: Rc::clone(&target_out),
                handle_out: Rc::clone(&handle_out),
            },
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let mut active_sig = active_out.borrow().expect("active signal captured");
        let mut target_sig = target_out.borrow().expect("target signal captured");
        let handle = handle_out.borrow().expect("focus scope handle captured");

        let flush = |dom: &mut VirtualDom| {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        };
        let focus_id = |id: &str| {
            crate::foundation::browser::focus_element_sync_or_defer(
                id,
                crate::foundation::browser::FocusOptions::new(true),
            );
        };
        let active_id = || {
            doc.active_element()
                .and_then(|el| el.id())
                .unwrap_or_default()
        };

        // (a) Active T1 -> T2 restore_target_id transition updates close-focus target to T2.
        focus_id("fs-sw-t1");
        dom.in_scope(ScopeId::ROOT, || {
            target_sig.set(Some("fs-sw-t1".to_string()));
            handle.mark_trigger_open();
            active_sig.set(true);
        });
        flush(&mut dom);
        focus_id("fs-sw-content");
        assert_eq!(active_id(), "fs-sw-content");

        dom.in_scope(ScopeId::ROOT, || {
            target_sig.set(Some("fs-sw-t2".to_string()));
        });
        flush(&mut dom);

        dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus(false);
            active_sig.set(false);
        });
        flush(&mut dom);
        assert_eq!(
            active_id(),
            "fs-sw-t2",
            "active T1 -> T2 restore_target_id switch must restore focus to T2 on close"
        );

        // (b) Programmatic open from external button preserves opened_without_trigger even if
        // restore_target_id changes while active without mark_trigger_open().
        focus_id("fs-sw-ext");
        dom.in_scope(ScopeId::ROOT, || {
            target_sig.set(Some("fs-sw-t1".to_string()));
            active_sig.set(true);
        });
        flush(&mut dom);
        focus_id("fs-sw-content");
        assert_eq!(active_id(), "fs-sw-content");

        dom.in_scope(ScopeId::ROOT, || {
            target_sig.set(Some("fs-sw-t2".to_string()));
        });
        flush(&mut dom);

        dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus(false);
            active_sig.set(false);
        });
        flush(&mut dom);
        assert_eq!(
            active_id(),
            "fs-sw-ext",
            "programmatic open must still restore external invoking button when not switched via trigger"
        );

        // (c) Programmatic open followed by interactive trigger switch (mark_trigger_open)
        // clears opened_without_trigger and restores focus to T2 on close.
        focus_id("fs-sw-ext");
        dom.in_scope(ScopeId::ROOT, || {
            target_sig.set(Some("fs-sw-t1".to_string()));
            active_sig.set(true);
        });
        flush(&mut dom);
        focus_id("fs-sw-content");

        dom.in_scope(ScopeId::ROOT, || {
            handle.mark_trigger_open();
            target_sig.set(Some("fs-sw-t2".to_string()));
        });
        flush(&mut dom);

        dom.in_scope(ScopeId::ROOT, || {
            handle.apply_close_focus(false);
            active_sig.set(false);
        });
        flush(&mut dom);
        assert_eq!(
            active_id(),
            "fs-sw-t2",
            "interactive trigger switch while open must clear opened_without_trigger and restore T2"
        );
    });
}
