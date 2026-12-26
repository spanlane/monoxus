use oxidase::WatcherGuard;
use oxidase::watcher::{DismissOptions, FloatingAutoUpdateEvent, PresenceMonitorFallback};
use ui_sdk::foundation::shared::ElementSize;

use crate::foundation::overlay::{PresenceCloseCycleId, Rect, Rect2D};

#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PresenceMonitorEvent {
    Fallback {
        cycle_id: PresenceCloseCycleId,
        reason: PresenceMonitorFallback,
    },
    AnimationEnd {
        cycle_id: PresenceCloseCycleId,
        animation_name: String,
    },
    AnimationCancel {
        cycle_id: PresenceCloseCycleId,
        animation_name: String,
    },
    TransitionEnd {
        cycle_id: PresenceCloseCycleId,
        property_name: String,
    },
    TransitionCancel {
        cycle_id: PresenceCloseCycleId,
        property_name: String,
    },
    Stopped {
        cycle_id: PresenceCloseCycleId,
    },
}

/// Starts an event-driven presence monitor; resolved `Missing`, `Hidden`, and
/// `NoAnimation` states complete immediately without a wall-clock fallback.
#[doc(hidden)]
pub fn start_presence_monitor(
    root_id: &str,
    cycle_id: PresenceCloseCycleId,
    mut on_event: impl FnMut(PresenceMonitorEvent) + 'static,
) -> WatcherGuard {
    let runtime = dioxus::core::Runtime::try_current();
    oxidase::watcher::watch_presence(
        root_id,
        cycle_id.get(),
        move |payload: oxidase::watcher::PresenceEvent| {
            let _guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            let event = match payload {
                oxidase::watcher::PresenceEvent::Fallback { cycle_id, reason } => {
                    PresenceMonitorEvent::Fallback {
                        cycle_id: PresenceCloseCycleId::from_raw(cycle_id),
                        reason,
                    }
                }
                oxidase::watcher::PresenceEvent::AnimationEnd {
                    cycle_id,
                    animation_name,
                } => PresenceMonitorEvent::AnimationEnd {
                    cycle_id: PresenceCloseCycleId::from_raw(cycle_id),
                    animation_name,
                },
                oxidase::watcher::PresenceEvent::AnimationCancel {
                    cycle_id,
                    animation_name,
                } => PresenceMonitorEvent::AnimationCancel {
                    cycle_id: PresenceCloseCycleId::from_raw(cycle_id),
                    animation_name,
                },
                oxidase::watcher::PresenceEvent::TransitionEnd {
                    cycle_id,
                    property_name,
                } => PresenceMonitorEvent::TransitionEnd {
                    cycle_id: PresenceCloseCycleId::from_raw(cycle_id),
                    property_name,
                },
                oxidase::watcher::PresenceEvent::TransitionCancel {
                    cycle_id,
                    property_name,
                } => PresenceMonitorEvent::TransitionCancel {
                    cycle_id: PresenceCloseCycleId::from_raw(cycle_id),
                    property_name,
                },
                oxidase::watcher::PresenceEvent::Stopped { cycle_id } => {
                    PresenceMonitorEvent::Stopped {
                        cycle_id: PresenceCloseCycleId::from_raw(cycle_id),
                    }
                }
            };
            on_event(event);
        },
    )
    .unwrap_or_else(|_| WatcherGuard::noop())
}

#[doc(hidden)]
pub fn start_floating_auto_update_monitor(
    anchor_ids: &[&str],
    content_id: &str,
    mut on_event: impl FnMut(FloatingAutoUpdateEvent) + 'static,
) -> WatcherGuard {
    let live_scope = super::LiveScopeHandle::capture_current();
    oxidase::watcher::watch_floating_auto_update(
        anchor_ids,
        content_id,
        move |payload: oxidase::watcher::FloatingAutoUpdateEvent| {
            let event = match payload {
                oxidase::watcher::FloatingAutoUpdateEvent::Scroll => {
                    FloatingAutoUpdateEvent::Scroll
                }
                oxidase::watcher::FloatingAutoUpdateEvent::Update => {
                    FloatingAutoUpdateEvent::Update
                }
            };
            if let Some(scope) = &live_scope {
                scope.run(|| on_event(event));
            } else {
                on_event(event);
            }
        },
    )
    .unwrap_or_else(|_| WatcherGuard::noop())
}

#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentDismissEvent {
    PointerDown { path_ids: Vec<String> },
    Click { path_ids: Vec<String> },
    FocusIn { path_ids: Vec<String> },
    Escape,
}

#[doc(hidden)]
#[allow(dead_code)]
pub fn start_document_dismiss_monitor(
    on_event: impl FnMut(DocumentDismissEvent) + 'static,
) -> WatcherGuard {
    start_document_dismiss_monitor_with_boundaries(&[], on_event)
}

#[doc(hidden)]
pub fn start_document_dismiss_monitor_with_boundaries(
    boundaries: &[&str],
    on_event: impl FnMut(DocumentDismissEvent) + 'static,
) -> WatcherGuard {
    start_document_dismiss_monitor_with_options(DismissOptions::new(boundaries), on_event)
}

#[doc(hidden)]
pub fn start_document_dismiss_monitor_with_options(
    options: DismissOptions,
    mut on_event: impl FnMut(DocumentDismissEvent) + 'static,
) -> WatcherGuard {
    let runtime = dioxus::core::Runtime::try_current();
    oxidase::watcher::watch_document_dismiss_with_options(
        options,
        move |payload: oxidase::watcher::DismissEvent| {
            let _guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            let event = match payload {
                oxidase::watcher::DismissEvent::PointerDown { path_ids } => {
                    DocumentDismissEvent::PointerDown { path_ids }
                }
                oxidase::watcher::DismissEvent::Click { path_ids } => {
                    DocumentDismissEvent::Click { path_ids }
                }
                oxidase::watcher::DismissEvent::FocusIn { path_ids } => {
                    DocumentDismissEvent::FocusIn { path_ids }
                }
                oxidase::watcher::DismissEvent::Escape => DocumentDismissEvent::Escape,
            };
            on_event(event);
        },
    )
    .unwrap_or_else(|_| WatcherGuard::noop())
}

pub fn get_element_client_rect(id: &str) -> Option<Rect2D> {
    let doc = oxidase::dom::document();
    doc.measure_rect(id)
        .map(|rect| Rect2D::new(rect.x, rect.y, rect.width, rect.height))
}

/// Returns the CSSOM computed `z-index` string (`"auto"` or integer string) for `element_id`.
pub fn get_element_computed_z_index(element_id: &str) -> Option<String> {
    oxidase::dom::document().computed_z_index_by_id(element_id)
}

/// Returns the CSSOM computed `z-index` string (`"auto"` or integer string) for `element`.
#[doc(hidden)]
#[allow(dead_code)]
pub fn computed_z_index_for_element(element: &oxidase::dom::Element) -> Option<String> {
    element.computed_z_index()
}

pub fn query_descendant_order(
    root_id: &str,
    candidate_ids: &[&str],
) -> Result<Vec<String>, oxidase::error::HostError> {
    oxidase::dom::document().query_descendant_order(root_id, candidate_ids)
}

/// Measures the unscaled natural border-box size of an element without animation or transition constraints.
#[doc(hidden)]
#[allow(dead_code)]
pub fn measure_element_without_animation(element_id: &str) -> Option<ElementSize> {
    let doc = oxidase::dom::Document::current()?;
    doc.measure_without_animation(element_id)
        .map(|(width, height)| ElementSize { width, height })
}

/// Measures the unscaled natural `height: auto` border-box height of an element, overriding
/// constrained height rules such as `[data-starting-style] { height: 0 }` or CSS custom properties.
#[doc(hidden)]
#[allow(dead_code)]
pub fn measure_element_auto_height(element_id: &str) -> Option<f64> {
    let doc = oxidase::dom::Document::current()?;
    doc.measure_auto_height(element_id)
}

/// Measures the natural `(width, height)` of a disclosure panel even while `[data-starting-style]`
/// sets `height: 0` or while a CSS keyframe animation starts at `height: 0`.
#[doc(hidden)]
#[allow(dead_code)]
pub fn measure_disclosure_natural_size(element_id: &str) -> Option<ElementSize> {
    let auto_h = measure_element_auto_height(element_id).filter(|h| h.is_finite() && *h > 0.0);
    let no_anim = measure_element_without_animation(element_id);

    let width = no_anim
        .map(|s| s.width)
        .filter(|w| w.is_finite() && *w > 0.0)
        .or_else(|| {
            get_element_client_rect(element_id)
                .map(|r| r.width)
                .filter(|w| w.is_finite() && *w > 0.0)
        })
        .unwrap_or(0.0);

    let height = auto_h
        .or_else(|| {
            no_anim
                .map(|s| s.height)
                .filter(|h| h.is_finite() && *h > 0.0)
        })
        .or_else(|| {
            super::viewport::get_element_scroll_metrics(element_id)
                .map(|m| m.scroll_height)
                .filter(|h| h.is_finite() && *h > 0.0)
        })
        .or_else(|| {
            get_element_client_rect(element_id)
                .map(|r| r.height)
                .filter(|h| h.is_finite() && *h > 0.0)
        })
        .unwrap_or(0.0);

    (width > 0.0 || height > 0.0).then_some(ElementSize { width, height })
}

/// Returns `true` if the target element currently has a running or pending CSS animation or transition.
#[doc(hidden)]
#[allow(dead_code)]
pub fn is_element_animating(element_id: &str) -> bool {
    oxidase::dom::Document::current().is_some_and(|doc| doc.is_element_animating(element_id))
}

/// Measures the CSSOM `offsetLeft`/`offsetTop`/`offsetWidth`/`offsetHeight` rect of `id`
/// relative to its `offsetParent` without CSS transform adjustments.
#[allow(dead_code)]
pub fn get_element_offset_rect(id: &str) -> Option<Rect> {
    let doc = oxidase::dom::Document::current()?;
    let el = doc.element_by_id(id)?;
    let rect = el.offset_rect()?;
    Some(Rect::new(
        rect.x as f32,
        rect.y as f32,
        rect.width as f32,
        rect.height as f32,
    ))
}

pub use oxidase::dom::DomChildrenSnapshot;

/// Deep-clones all child nodes of `source_id` into an opaque snapshot with `id` attributes
/// recursively stripped so mounted clones never collide with live DOM IDs.
#[doc(hidden)]
pub fn capture_children_snapshot(source_id: &str) -> Option<DomChildrenSnapshot> {
    if source_id.is_empty() {
        return None;
    }
    oxidase::dom::Document::current()?.capture_children_snapshot(source_id)
}

/// Replaces all children of `target_id` with cloned nodes from `snapshot`.
#[doc(hidden)]
pub fn mount_children_snapshot(target_id: &str, snapshot: &DomChildrenSnapshot) -> bool {
    if target_id.is_empty() {
        return false;
    }
    oxidase::dom::Document::current()
        .is_some_and(|doc| doc.mount_children_snapshot(target_id, snapshot))
}

/// Temporarily applies inline style overrides across one or more elements (suspending
/// transitions/animations), measures `target_id`'s untransformed border-box `(width, height)`,
/// and restores all original inline properties and `!important` priorities.
#[doc(hidden)]
pub fn measure_with_style_overrides(
    target_id: &str,
    overrides: &[(&str, &[(&str, Option<&str>)])],
) -> Option<(f64, f64)> {
    if target_id.is_empty() {
        return None;
    }
    oxidase::dom::Document::current()?.measure_with_style_overrides(target_id, overrides)
}

/// Watches `element_id` via `observe_transition_lifecycle` and invokes `on_finish` once
/// after all running CSS transitions/animations finish (or on the next frame if none run).
#[doc(hidden)]
pub fn watch_animations_finish(
    element_id: &str,
    on_finish: impl FnOnce() + 'static,
) -> WatcherGuard {
    if element_id.is_empty() {
        return WatcherGuard::noop();
    }
    let mut callback = Some(on_finish);
    start_presence_monitor(
        element_id,
        PresenceCloseCycleId::from_raw(1),
        move |evt| {
            if matches!(evt, PresenceMonitorEvent::Stopped { .. }) {
                return;
            }
            if let Some(cb) = callback.take() {
                cb();
            }
        },
    )
}
