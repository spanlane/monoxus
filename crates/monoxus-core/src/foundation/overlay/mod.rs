//! Host-neutral overlay handle, nesting depth, grace corridor, focus scope, branch registry,
//! escape guard, dismiss layer, presence orchestration, and policy re-exports.

pub mod animating;
pub mod branch;
pub mod dismiss;
pub mod escape;
pub mod floating;
pub mod focus;
pub mod grace;
pub mod handle;
pub mod hover;
pub mod presence;

pub use self::animating::*;
pub use self::branch::*;
pub use self::dismiss::*;
pub use self::escape::*;
pub use self::floating::*;
pub use self::focus::*;
pub use self::grace::*;
pub use self::handle::*;
pub use self::hover::*;
pub use self::presence::*;
pub use ui_sdk::foundation::overlay::coordinator::*;

/// Monotonic nesting depth context shared across overlay primitives (`Dialog`, `Popover`,
/// `Tooltip`, `Select`, `PreviewCard`, `Menu`, `SubMenu`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct OverlayDepthContext {
    pub depth: u32,
}

impl OverlayDepthContext {
    pub const fn new(depth: u32) -> Self {
        Self { depth }
    }

    pub const fn base_z_index(&self) -> i32 {
        10_000 + (self.depth as i32) * 10
    }

    pub const fn backdrop_z_index(&self) -> i32 {
        self.base_z_index() + 1
    }

    pub const fn content_z_index(&self) -> i32 {
        self.base_z_index() + 2
    }

    pub const fn tooltip_z_index(&self) -> i32 {
        self.base_z_index() + 5
    }

    pub const fn next(&self) -> Self {
        Self {
            depth: self.depth.saturating_add(1),
        }
    }
}

/// Returns the inherited [`OverlayDepthContext`], defaulting to root `depth = 0`.
///
/// Captures the ancestor depth once on mount via `use_hook` so components that also provide
/// `depth.next()` to their children never self-consume their own context on re-render.
pub fn use_overlay_depth() -> OverlayDepthContext {
    dioxus::prelude::use_hook(|| {
        dioxus::prelude::try_consume_context::<OverlayDepthContext>()
            .unwrap_or(OverlayDepthContext { depth: 0 })
    })
}
