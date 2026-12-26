use monoxus::foundation::compose::project_attrs_as_child;
use std::{cell::RefCell, rc::Rc};
use std::{future::Future, pin::pin, task::Context, time::Duration};

use dioxus::prelude::*;
use monoxus_dom_navigation::avatar::{
    AVATAR_PARTS, Avatar, AvatarFallback, AvatarImage, AvatarImageLoadingStatus, AvatarPart,
    AvatarRoot, AvatarStateMachine, Fallback, Image,
};
use monoxus::foundation::compose::Slottable;

fn poll_once<F: Future>(future: F) {
    struct ThreadWaker(std::thread::Thread);
    impl std::task::Wake for ThreadWaker {
        fn wake(self: std::sync::Arc<Self>) {
            self.0.unpark();
        }
    }

    let waker = std::task::Waker::from(std::sync::Arc::new(ThreadWaker(std::thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    let deadline = std::time::Instant::now() + Duration::from_millis(100);
    loop {
        if future.as_mut().poll(&mut context).is_ready() {
            break;
        }
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        std::thread::park_timeout(remaining);
    }
}

#[test]
fn avatar_public_parts_and_aliases_are_stable() {
    assert_eq!(
        AVATAR_PARTS,
        [AvatarPart::Root, AvatarPart::Image, AvatarPart::Fallback]
    );
    assert_eq!(AVATAR_PARTS[0].as_str(), "root");
    assert_eq!(AVATAR_PARTS[1].as_str(), "image");
    assert_eq!(AVATAR_PARTS[2].as_str(), "fallback");
}

#[test]
fn avatar_as_child_projection_preserves_one_target_and_attributes() {
    let status = AvatarImageLoadingStatus::Error;
    let root = monoxus_dom_navigation::avatar::AvatarRootAttributes::new(status);
    let (target, attrs, content) =
        project_attrs_as_child(&root, "section", Slottable::new("fallback"));
    assert_eq!(target, "section");
    assert_eq!(content, "fallback");
    assert_eq!(attrs.data_status, "error");

    let (_, image, _) = project_attrs_as_child(
        &monoxus_dom_navigation::avatar::AvatarImageAttributes::new(AvatarImageLoadingStatus::Loaded),
        "img",
        Slottable::new(()),
    );
    assert_eq!(image.data_status, "loaded");

    let (_, fallback, _) = project_attrs_as_child(
        &monoxus_dom_navigation::avatar::AvatarFallbackAttributes::new(status),
        "span",
        Slottable::new(()),
    );
    assert_eq!(fallback.data_status, "error");
}

#[test]
fn stale_source_results_cannot_publish_after_replacement() {
    let mut machine = AvatarStateMachine::new();
    let old = machine.begin_generation();
    assert!(
        machine
            .transition(old, AvatarImageLoadingStatus::Loading)
            .is_some()
    );
    let new = machine.begin_generation();
    assert_eq!(
        machine.transition(old, AvatarImageLoadingStatus::Loaded),
        None
    );
    assert_eq!(
        machine.transition(new, AvatarImageLoadingStatus::Error),
        Some(AvatarImageLoadingStatus::Error)
    );
}

#[component]
fn AvatarMountScenario(statuses: Rc<RefCell<Vec<AvatarImageLoadingStatus>>>) -> Element {
    rsx! {
        AvatarRoot {
            AvatarImage {
                src: "",
                on_loading_status_change: move |status| statuses.borrow_mut().push(status),
            }
            AvatarFallback { delay_ms: 0, "fallback" }
        }
    }
}

#[test]
fn empty_source_mounts_and_publishes_error() {
    let statuses = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        AvatarMountScenario,
        AvatarMountScenarioProps {
            statuses: statuses.clone(),
        },
    );
    dom.rebuild_in_place();
    poll_once(dom.wait_for_work());
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(&*statuses.borrow(), &[AvatarImageLoadingStatus::Error]);
}

#[component]
fn ControlledAvatarScenario() -> Element {
    rsx! {
        Avatar {
            loading_status: AvatarImageLoadingStatus::Loaded,
            Image { src: "portrait.png".to_string() }
            Fallback { "fallback" }
        }
    }
}

#[test]
fn controlled_loaded_avatar_mounts_image_and_aliases() {
    let mut dom = VirtualDom::new(ControlledAvatarScenario);
    dom.rebuild_in_place();
}

#[test]
fn avatar_root_unchanged_parent_rerender_does_not_rerender_children() {
    #[component]
    fn RenderCountingChild(render_count: Rc<RefCell<usize>>) -> Element {
        let ctx = monoxus_dom_navigation::avatar::use_avatar_context();
        let _status = ctx.status();
        *render_count.borrow_mut() += 1;
        rsx! { span { "child" } }
    }

    #[component]
    fn ParentHost(
        tick_holder: Rc<RefCell<Option<Signal<usize>>>>,
        child_renders: Rc<RefCell<usize>>,
    ) -> Element {
        let tick = use_signal(|| 0usize);
        *tick_holder.borrow_mut() = Some(tick);
        let _read_tick = tick();
        rsx! {
            AvatarRoot {
                loading_status: AvatarImageLoadingStatus::Loaded,
                RenderCountingChild {
                    render_count: child_renders,
                }
            }
        }
    }

    let tick_holder = Rc::new(RefCell::new(None));
    let child_renders = Rc::new(RefCell::new(0usize));
    let mut dom = VirtualDom::new_with_props(
        ParentHost,
        ParentHostProps {
            tick_holder: tick_holder.clone(),
            child_renders: child_renders.clone(),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(*child_renders.borrow(), 1);

    let mut tick = tick_holder.borrow().expect("tick signal captured");
    dom.in_scope(ScopeId::APP, || tick.set(1));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.in_scope(ScopeId::APP, || tick.set(2));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert_eq!(
        *child_renders.borrow(),
        1,
        "FM-COL-1: unchanged AvatarRoot parent re-renders must not invalidate context signals or re-render children"
    );
}

#[cfg(feature = "native")]
#[test]
fn test_native_avatar_fallback_delay_does_not_restart_on_status_transition() {
    use crate::common::native_fixture::*;

    #[component]
    fn AvatarDelayTransitionScenario() -> Element {
        let mut status = use_signal(|| AvatarImageLoadingStatus::Idle);
        rsx! {
            div {
                button {
                    id: "ava-set-loading",
                    r#type: "button",
                    onclick: move |_| status.set(AvatarImageLoadingStatus::Loading),
                    "Loading"
                }
                button {
                    id: "ava-set-error",
                    r#type: "button",
                    onclick: move |_| status.set(AvatarImageLoadingStatus::Error),
                    "Error"
                }
                button {
                    id: "ava-set-loaded",
                    r#type: "button",
                    onclick: move |_| status.set(AvatarImageLoadingStatus::Loaded),
                    "Loaded"
                }
                AvatarRoot {
                    id: "ava-delay-root",
                    loading_status: status(),
                    AvatarFallback {
                        id: "ava-delay-fallback",
                        delay_ms: 40,
                        "AB"
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(AvatarDelayTransitionScenario);

    // Initially hidden before 40ms delay elapses
    assert!(
        harness.query("#ava-delay-fallback").is_none(),
        "FM-W2-AVA: AvatarFallback(delay_ms: 40) must stay hidden before delay elapses"
    );

    // Wait past 40ms delay -> fallback becomes visible in Idle state
    std::thread::sleep(Duration::from_millis(80));
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#ava-delay-fallback").is_some(),
        "FM-W2-AVA: AvatarFallback must appear once delay_ms elapses"
    );
    assert_eq!(
        harness
            .attr("#ava-delay-fallback", "data-status")
            .as_deref(),
        Some("idle")
    );

    // Transition Idle -> Loading: must stay immediately visible (no timer restart / flash)
    click_and_pump(&mut harness, "#ava-set-loading");
    assert!(
        harness.query("#ava-delay-fallback").is_some(),
        "FM-W2-AVA: Idle -> Loading after delay must not restart timer or hide fallback"
    );
    assert_eq!(
        harness
            .attr("#ava-delay-fallback", "data-status")
            .as_deref(),
        Some("loading")
    );

    // Transition Loading -> Error: must stay immediately visible (no timer restart / flash)
    click_and_pump(&mut harness, "#ava-set-error");
    assert!(
        harness.query("#ava-delay-fallback").is_some(),
        "FM-W2-AVA: Loading -> Error after delay must not restart timer or hide fallback"
    );
    assert_eq!(
        harness
            .attr("#ava-delay-fallback", "data-status")
            .as_deref(),
        Some("error")
    );

    // Transition Error -> Loaded: fallback hides
    click_and_pump(&mut harness, "#ava-set-loaded");
    assert!(
        harness.query("#ava-delay-fallback").is_none(),
        "FM-W2-AVA: AvatarFallback must hide when status becomes Loaded"
    );
}

#[cfg(feature = "native")]
#[test]
fn native_avatar_unmounting_image_resets_status_to_idle_and_restores_fallback() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, click_and_pump, mount_native_scenario};

    #[component]
    fn UnmountImageScenario() -> Element {
        let mut show_image = use_signal(|| true);
        rsx! {
            div {
                button {
                    id: "ava-toggle-img",
                    onclick: move |_| show_image.toggle(),
                    "toggle"
                }
                AvatarRoot {
                    id: "ava-unmount-root",
                    if show_image() {
                        AvatarImage {
                            id: "ava-unmount-img",
                            src: "",
                            alt: "demo",
                        }
                    }
                    AvatarFallback {
                        id: "ava-unmount-fb",
                        delay_ms: 0,
                        "MX"
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(UnmountImageScenario);

    // Empty src transitions root to "error" while image is mounted.
    assert_eq!(
        harness.attr("#ava-unmount-root", "data-status").as_deref(),
        Some("error")
    );
    assert!(harness.query("#ava-unmount-fb").is_some());

    // Unmounting AvatarImage resets root status back to "idle" and keeps Fallback visible.
    click_and_pump(&mut harness, "#ava-toggle-img");
    assert_eq!(
        harness.attr("#ava-unmount-root", "data-status").as_deref(),
        Some("idle")
    );
    assert!(harness.query("#ava-unmount-fb").is_some());
}

#[cfg(feature = "native")]
#[test]
fn native_avatar_keep_mounted_and_delay_alias_contract() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    #[component]
    fn KeepMountedAndDelayScenario() -> Element {
        rsx! {
            AvatarRoot {
                id: "ava-km-root",
                loading_status: AvatarImageLoadingStatus::Loading,
                AvatarImage {
                    id: "ava-km-img",
                    src: "https://example.invalid/avatar.png",
                    alt: "User",
                    keep_mounted: true,
                }
                AvatarFallback {
                    id: "ava-km-fb",
                    delay: 0,
                    "LT"
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(KeepMountedAndDelayScenario);

    assert!(harness.query("#ava-km-img").is_some());
    assert_eq!(
        harness.attr("#ava-km-img", "aria-hidden").as_deref(),
        Some("true")
    );
    assert!(harness.attr("#ava-km-img", "data-loading").is_some());
    assert!(harness.attr("#ava-km-img", "data-error").is_none());
    assert_eq!(
        harness.attr("#ava-km-img", "data-status").as_deref(),
        Some("loading")
    );
    assert!(harness.query("#ava-km-fb").is_some());
    assert_eq!(harness.text_content("#ava-km-fb"), "LT");
}
