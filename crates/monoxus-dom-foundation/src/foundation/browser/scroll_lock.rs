use oxidase::dom::{ModalShieldGuard, ModalShieldMode, ScrollLockOptions};

#[doc(hidden)]
#[allow(dead_code)]
pub fn shield_external_dom(keep_ids: &[&str], mode: ModalShieldMode) -> ModalShieldGuard {
    let mut extended: Vec<&str> = Vec::with_capacity(keep_ids.len() + 1);
    extended.extend_from_slice(keep_ids);
    if !extended.contains(&super::announce::LIVE_ANNOUNCER_ID) {
        extended.push(super::announce::LIVE_ANNOUNCER_ID);
    }
    oxidase::dom::shield_others_with_mode(&extended, mode)
}

#[doc(hidden)]
#[allow(dead_code)]
pub fn acquire_scroll_lock(lock_id: &str) {
    oxidase::dom::acquire_scroll_lock(lock_id);
}

#[doc(hidden)]
pub fn acquire_scroll_lock_with_options(lock_id: &str, prevent_body_pointer_events: bool) {
    oxidase::dom::acquire_scroll_lock_with_options(
        lock_id,
        ScrollLockOptions {
            prevent_body_pointer_events,
        },
    );
}

#[doc(hidden)]
pub fn is_body_pointer_events_locked() -> bool {
    oxidase::dom::is_body_pointer_events_locked()
}

#[doc(hidden)]
pub fn release_scroll_lock(lock_id: &str, restore_delay: Option<u64>) {
    oxidase::dom::release_scroll_lock(lock_id, restore_delay);
}

#[doc(hidden)]
pub fn set_body_user_select_none() {
    let doc = oxidase::dom::document();
    doc.set_body_user_select_none();
}

#[doc(hidden)]
pub fn restore_body_user_select() {
    let doc = oxidase::dom::document();
    doc.restore_body_user_select();
}
