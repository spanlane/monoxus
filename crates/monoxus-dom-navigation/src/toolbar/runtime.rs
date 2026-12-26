use monoxus_dom_foundation::foundation::host::dom_host;

use super::state::Toolbar;

pub use monoxus_core::toolbar::{ToolbarRuntime, use_toolbar_runtime_with_host};

pub fn use_toolbar_runtime(toolbar: Toolbar, root_dom_id: String) -> ToolbarRuntime {
    use_toolbar_runtime_with_host(toolbar, root_dom_id, dom_host())
}
