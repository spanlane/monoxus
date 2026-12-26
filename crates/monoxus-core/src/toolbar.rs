use dioxus::prelude::*;
use ui_sdk::toggle_group::ToggleGroupOrientation;
use ui_sdk::toolbar::{Toolbar, ToolbarRootAttributes};

use crate::{
    foundation::{
        roving_focus::{RovingFocusRuntime, use_roving_focus_group_with_host},
        shared::{Direction, Orientation, ScopeHandle},
        state::sync_signal,
    },
    host::{HostHandle, NOOP_HOST, use_monoxus_host_or},
};

#[derive(Clone)]
pub struct ToolbarRuntime {
    pub roving: RovingFocusRuntime,
    pub orientation: Signal<Orientation>,
    pub dir: Signal<Direction>,
    pub loop_focus: Signal<bool>,
    pub disabled: Signal<bool>,
    pub root_id: Signal<String>,
    pub root_dom_id: Signal<String>,
}

#[derive(Clone)]
pub struct ToolbarRootContext {
    pub runtime: ToolbarRuntime,
}

pub use ToolbarRootContext as ToolbarContext;

pub fn provide_toolbar_context(ctx: ToolbarRootContext) {
    use_context_provider(|| ctx);
}

pub fn try_use_toolbar_context() -> Option<ToolbarRootContext> {
    try_consume_context::<ToolbarRootContext>()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ToolbarGroupContext {
    pub disabled: Signal<bool>,
}

impl ToolbarGroupContext {
    pub fn is_disabled(&self) -> bool {
        *self.disabled.read()
    }

    pub fn is_disabled_peek(&self) -> bool {
        self.disabled.try_peek().map(|d| *d).unwrap_or(false)
    }
}

pub fn provide_toolbar_group_context(ctx: ToolbarGroupContext) {
    use_context_provider(|| ctx);
}

pub fn try_use_toolbar_group_context() -> Option<ToolbarGroupContext> {
    try_consume_context::<ToolbarGroupContext>()
}

pub fn use_toolbar_runtime_with_host(
    toolbar: Toolbar,
    root_dom_id: String,
    host: HostHandle,
) -> ToolbarRuntime {
    let roving = use_roving_focus_group_with_host(toolbar.roving_config(), None, root_dom_id, host);
    ToolbarRuntime {
        roving,
        orientation: use_signal(|| toolbar.normalized_orientation()),
        dir: use_signal(|| toolbar.dir()),
        loop_focus: use_signal(|| toolbar.loop_focus()),
        disabled: use_signal(|| toolbar.is_disabled()),
        root_id: use_signal(|| toolbar.relationships().root_id().to_owned()),
        root_dom_id: roving.root_dom_id,
    }
}

pub fn use_toolbar_runtime(toolbar: Toolbar, root_dom_id: String) -> ToolbarRuntime {
    let host = use_monoxus_host_or(NOOP_HOST);
    use_toolbar_runtime_with_host(toolbar, root_dom_id, host)
}

impl ToolbarRuntime {
    pub fn state(&self) -> Toolbar {
        let scope = ScopeHandle::root("toolbar").child((self.root_id)());
        Toolbar::new(scope)
            .with_orientation((self.orientation)())
            .with_direction((self.dir)())
            .with_loop_focus((self.loop_focus)())
            .with_disabled((self.disabled)())
    }

    pub fn is_disabled(&self) -> bool {
        *self.disabled.read()
    }

    pub fn is_disabled_peek(&self) -> bool {
        self.disabled.try_peek().map(|d| *d).unwrap_or(false)
    }

    pub fn set_disabled(&self, disabled: bool) {
        let mut sig = self.disabled;
        sync_signal(&mut sig, disabled);
    }

    pub fn sync_props(
        &self,
        orientation: Orientation,
        dir: Direction,
        loop_focus: bool,
        root_dom_id: &str,
    ) {
        let normalized = match orientation {
            Orientation::Vertical => Orientation::Vertical,
            Orientation::Horizontal | Orientation::Both => Orientation::Horizontal,
        };
        let mut ori_sig = self.orientation;
        sync_signal(&mut ori_sig, normalized);
        let mut dir_sig = self.dir;
        sync_signal(&mut dir_sig, dir);
        let mut loop_sig = self.loop_focus;
        sync_signal(&mut loop_sig, loop_focus);
        self.roving.set_root_dom_id(root_dom_id);
        let scope = ScopeHandle::root("toolbar").child(self.root_id.peek().clone());
        let config = Toolbar::new(scope)
            .with_orientation(normalized)
            .with_direction(dir)
            .with_loop_focus(loop_focus)
            .roving_config();
        self.roving.set_config(config);
    }

    pub fn toggle_group_orientation(&self) -> ToggleGroupOrientation {
        self.state().toggle_group_orientation()
    }

    pub fn root_attributes(&self) -> ToolbarRootAttributes {
        self.state().root_attributes()
    }
}
