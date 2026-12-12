pub use monoxus_core::foundation::roving_focus::{
    RovingFocusRuntime, key_to_roving_str, roving_modifiers_from_keyboard,
    use_roving_focus_group_with_host, use_roving_focus_item,
};
pub use ui_sdk::foundation::roving_focus::*;

pub fn use_roving_focus_group(
    config: RovingFocusConfig,
    initial_tab_stop: Option<String>,
    root_dom_id: impl Into<String>,
) -> RovingFocusRuntime {
    use_roving_focus_group_with_host(
        config,
        initial_tab_stop,
        root_dom_id,
        crate::foundation::host::dom_host(),
    )
}
