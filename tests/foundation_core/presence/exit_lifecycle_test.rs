//! Native Presence Exit Animation Dogfooding Test
//!
//! Verifies that Monoxus overlay presence unmount is driven directly by native
//! CSS AnimationEvent (onanimationend) in Blitz Native without thread::sleep fallbacks.

use crate::common;
use common::native_fixture::*;
use dioxus::prelude::*;
use monoxus::foundation::overlay::{Presence, PresenceState, use_presence};

#[test]
fn test_native_presence_exit_animation_unmount() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn presence_scenario() -> Element {
        let mut presence = use_signal(|| Presence::new(true).with_retained_mount(true));

        rsx! {
            style {
                "@keyframes exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}"
            }
            if presence.read().is_mounted() {
                div {
                    id: "exit-target",
                    style: if presence.read().state() == PresenceState::Suspended {
                        "animation: exit-fade 0.2s linear forwards;"
                    } else {
                        "opacity: 1;"
                    },
                    onanimationend: move |_| {
                        // Direct synchronous unmount triggered by native onanimationend
                        presence.write().complete_unmount();
                    },
                    button {
                        id: "close-trigger",
                        onclick: move |_| {
                            presence.write().sync(false);
                        },
                        "Close"
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(presence_scenario);
    assert!(
        harness.query("#exit-target").is_some(),
        "Initial mount confirmed"
    );

    // Step 1: Click close trigger -> presence transitions to Suspended, node retained for exit animation
    click_and_pump(&mut harness, "#close-trigger");
    assert!(
        harness.query("#exit-target").is_some(),
        "Node retained during exit animation"
    );

    // Step 2: Advance simulated animation clock past 0.2s duration (zero thread::sleep!)
    harness.tick(0.25);
    harness.pump();

    // Step 3: Verify node is completely unmounted via native onanimationend event
    assert!(
        harness.query("#exit-target").is_none(),
        "Node unmounted on native animationend"
    );
}

#[test]
fn fm_w1_guard_presence_handle_restores_animation_fill_mode_and_syncs_retain_mount() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn presence_restore_scenario() -> Element {
        let mut open_a = use_signal(|| true);
        let mut open_b = use_signal(|| true);
        let mut open_c = use_signal(|| true);
        let mut retain_c = use_signal(|| true);

        let pres_a = use_presence(open_a(), "presence-prior-fill", true, None);
        let pres_b = use_presence(open_b(), "presence-no-fill", true, None);
        let pres_c = use_presence(open_c(), "presence-retain-sync", retain_c(), None);

        let state_str = |s: PresenceState| match s {
            PresenceState::Unmounted => "unmounted",
            PresenceState::Mounted => "mounted",
            PresenceState::Suspended => "suspended",
        };

        rsx! {
            style {
                "@keyframes pres-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
                 .pres-exiting {{ animation: pres-exit-fade 0.2s linear; }}"
            }
            button {
                id: "close-fill-targets",
                onclick: move |_| {
                    open_a.set(false);
                    open_b.set(false);
                },
                "Close Fill Targets"
            }
            // Retained force_mount-style nodes stay in DOM across exit so we can verify restoration.
            div {
                id: "presence-prior-fill",
                class: if pres_a.state() == PresenceState::Suspended { "pres-exiting" } else { "" },
                style: "opacity: 1; animation-fill-mode: backwards;",
                "data-presence": state_str(pres_a.state()),
                "Prior Fill"
            }
            div {
                id: "presence-no-fill",
                class: if pres_b.state() == PresenceState::Suspended { "pres-exiting" } else { "" },
                style: "opacity: 1;",
                "data-presence": state_str(pres_b.state()),
                "No Fill"
            }
            button {
                id: "close-retain-target",
                onclick: move |_| open_c.set(false),
                "Close Retain"
            }
            button {
                id: "disable-retain-mount",
                onclick: move |_| retain_c.set(false),
                "Disable Retain"
            }
            if pres_c.should_render() {
                div {
                    id: "presence-retain-sync",
                    class: if pres_c.state() == PresenceState::Suspended { "pres-exiting" } else { "" },
                    "data-presence": state_str(pres_c.state()),
                    "Retain Target"
                }
            }
        }
    }

    let mut harness = mount_native_scenario(presence_restore_scenario);

    // 1. Trigger exit on both fill-mode targets -> transition to Suspended.
    click_and_pump(&mut harness, "#close-fill-targets");
    assert_eq!(
        harness
            .attr("#presence-prior-fill", "data-presence")
            .as_deref(),
        Some("suspended")
    );
    assert_eq!(
        harness
            .attr("#presence-no-fill", "data-presence")
            .as_deref(),
        Some("suspended")
    );

    // 2. Advance past 0.2s exit animation -> AnimationEnd completes close cycle and applies forwards guard.
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness
            .attr("#presence-prior-fill", "data-presence")
            .as_deref(),
        Some("unmounted")
    );
    assert_eq!(
        harness
            .attr("#presence-no-fill", "data-presence")
            .as_deref(),
        Some("unmounted")
    );

    // 3. Advance 1 frame -> next_frame restore task restores prior inline animation-fill-mode.
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    {
        let nid_a = harness.node("#presence-prior-fill");
        let nid_b = harness.node("#presence-no-fill");
        let base = harness.base();

        let decls_a = base
            .get_node(nid_a)
            .and_then(|n| {
                let block = n.element_data()?.style_attribute.as_ref()?;
                Some(format!("{:?}", block.read_with(&n.guard().read())))
            })
            .unwrap_or_default();
        let decls_a_lc = decls_a.to_ascii_lowercase();
        assert!(
            decls_a_lc.contains("backwards") && !decls_a_lc.contains("forwards"),
            "M-3: Prior inline animation-fill-mode: backwards must be restored after exit frame, got: {decls_a}"
        );

        let decls_b = base
            .get_node(nid_b)
            .and_then(|n| {
                let block = n.element_data()?.style_attribute.as_ref()?;
                Some(format!("{:?}", block.read_with(&n.guard().read())))
            })
            .unwrap_or_default();
        let decls_b_lc = decls_b.to_ascii_lowercase();
        assert!(
            !decls_b_lc.contains("forwards"),
            "M-3: Node without prior animation-fill-mode must not remain stuck at forwards after exit frame, got: {decls_b}"
        );
    }

    // 4. Reactive `retain_mount` sync: close -> Suspended -> flip retain_mount=false -> unmounts immediately.
    click_and_pump(&mut harness, "#close-retain-target");
    assert!(
        harness.query("#presence-retain-sync").is_some(),
        "Retained node must stay mounted while Suspended"
    );
    assert_eq!(
        harness
            .attr("#presence-retain-sync", "data-presence")
            .as_deref(),
        Some("suspended")
    );

    click_and_pump(&mut harness, "#disable-retain-mount");
    assert!(
        harness.query("#presence-retain-sync").is_none(),
        "M-3: Flipping retain_mount from true to false post-mount must immediately unmount Suspended presence"
    );
}

#[test]
fn p1_dec_05b_presence_exit_start_forwards_guard_holds_during_ending_and_restores_on_reopen() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn exit_start_guard_scenario() -> Element {
        let mut open = use_signal(|| true);
        let pres_plain = use_presence(open(), "p1-exit-plain", true, None);
        let pres_both = use_presence(open(), "p1-exit-both", true, None);

        rsx! {
            style {
                "@keyframes p1-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
                 .p1-exiting {{ animation: p1-exit-fade 0.3s linear; }}"
            }
            button {
                id: "p1-close-btn",
                onclick: move |_| open.set(false),
                "Close"
            }
            button {
                id: "p1-reopen-btn",
                onclick: move |_| open.set(true),
                "Reopen"
            }
            div {
                id: "p1-exit-plain",
                class: if pres_plain.state() == PresenceState::Suspended { "p1-exiting" } else { "" },
                style: "opacity: 1;",
                "Plain"
            }
            div {
                id: "p1-exit-both",
                class: if pres_both.state() == PresenceState::Suspended { "p1-exiting" } else { "" },
                style: "opacity: 1; animation-fill-mode: both;",
                "Both"
            }
        }
    }

    let style_css =
        |harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>, sel: &str| {
            let nid = harness.node(sel);
            let base = harness.base();
            let node = base.get_node(nid).unwrap();
            let mut css = String::new();
            if let Some(block) = node
                .element_data()
                .and_then(|el| el.style_attribute.as_ref())
            {
                let _ = block.read_with(&node.guard().read()).to_css(&mut css);
            }
            css.to_ascii_lowercase()
        };

    let mut harness = mount_native_scenario(exit_start_guard_scenario);

    // 1. Trigger exit -> while still Suspended (well before 0.3s animation finishes),
    //    `use_effect` post-mutation flush must already have applied `animation-fill-mode: forwards`
    //    on `#p1-exit-plain`, while preserving `both` (no downgrade) on `#p1-exit-both`.
    click_and_pump(&mut harness, "#p1-close-btn");
    advance_frame_and_pump(&mut harness, 0.05);

    let plain_ending = style_css(&harness, "#p1-exit-plain");
    assert!(
        plain_ending.contains("animation-fill-mode: forwards"),
        "P1-DEC-05b: PresenceHandle must apply animation-fill-mode: forwards at Ending start, got: {plain_ending}"
    );
    let both_ending = style_css(&harness, "#p1-exit-both");
    assert!(
        both_ending.contains("animation-fill-mode: both")
            && !both_ending.contains("animation-fill-mode: forwards"),
        "P1-DEC-05b: PresenceHandle must not downgrade inline animation-fill-mode: both to forwards, got: {both_ending}"
    );

    // 2. Reopen mid-exit -> `sync(true)` immediately clears the temporary `forwards` guard.
    click_and_pump(&mut harness, "#p1-reopen-btn");
    advance_frame_and_pump(&mut harness, 0.02);

    let plain_reopened = style_css(&harness, "#p1-exit-plain");
    assert!(
        !plain_reopened.contains("animation-fill-mode: forwards"),
        "P1-DEC-05b: Reopening mid-exit must clear animation-fill-mode: forwards immediately, got: {plain_reopened}"
    );
}

#[test]
fn test_presence_is_open_or_exiting_independent_of_keep_mounted() {
    use monoxus::foundation::overlay::use_presence_with_keep_mounted;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn keep_mounted_presence_scenario() -> Element {
        let mut open = use_signal(|| true);
        let pres = use_presence_with_keep_mounted(open(), "km-exit-target", true, true, None);

        rsx! {
            style {
                "@keyframes km-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
                 .km-exiting {{ animation: km-exit-fade 0.2s linear; }}"
            }
            button {
                id: "km-close-btn",
                onclick: move |_| open.set(false),
                "Close"
            }
            div {
                id: "km-exit-target",
                class: if pres.state() == PresenceState::Suspended { "km-exiting" } else { "" },
                "data-should-render": if pres.should_render() { "true" } else { "false" },
                "data-open-or-exiting": if pres.is_open_or_exiting() { "true" } else { "false" },
                "data-state": match pres.state() {
                    PresenceState::Mounted => "mounted",
                    PresenceState::Suspended => "suspended",
                    PresenceState::Unmounted => "unmounted",
                },
                "KeepMounted Target"
            }
        }
    }

    let mut harness = mount_native_scenario(keep_mounted_presence_scenario);
    assert_eq!(
        harness.attr("#km-exit-target", "data-open-or-exiting").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#km-exit-target", "data-should-render").as_deref(),
        Some("true")
    );

    // Close -> enters Suspended (exiting); both should_render and is_open_or_exiting are true.
    click_and_pump(&mut harness, "#km-close-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert_eq!(
        harness.attr("#km-exit-target", "data-state").as_deref(),
        Some("suspended")
    );
    assert_eq!(
        harness.attr("#km-exit-target", "data-open-or-exiting").as_deref(),
        Some("true"),
        "is_open_or_exiting must remain true while Suspended (exiting)"
    );
    assert_eq!(
        harness.attr("#km-exit-target", "data-should-render").as_deref(),
        Some("true")
    );

    // Finish exit animation -> transitions to Unmounted.
    // keep_mounted keeps should_render() == true, while is_open_or_exiting() flips to false.
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness.attr("#km-exit-target", "data-state").as_deref(),
        Some("unmounted")
    );
    assert_eq!(
        harness.attr("#km-exit-target", "data-should-render").as_deref(),
        Some("true"),
        "keep_mounted must keep should_render() true after Unmounted"
    );
    assert_eq!(
        harness.attr("#km-exit-target", "data-open-or-exiting").as_deref(),
        Some("false"),
        "is_open_or_exiting must return false once Unmounted even when keep_mounted == true"
    );
}
