//! `[KEEP-MONOXUS-BRAND]` Vaul-compatible attribute and CSS variable projections for `Drawer`.
//!
//! Vendored shadcn `style-*.css` rules target `[data-vaul-drawer-direction=...]`
//! selectors as well as legacy `--drawer-progress` and `--drawer-dim` custom
//! properties. Keeping these projections in `monoxus::compat` preserves CSS
//! compatibility without leaking brand strings into `ui-sdk`.
//!
//! Standard `--nested-drawers` and all `--drawer-*` Base UI variables live in
//! `ui_sdk::drawer::attrs`.

use dioxus::prelude::Attribute;
use ui_sdk::drawer::DrawerDirection;

/// Brand-compat attribute name matched by vendored shadcn drawer stylesheets.
pub const VAUL_DRAWER_DIRECTION_ATTR: &str = "data-vaul-drawer-direction";

/// Legacy compat CSS custom property representing normalized open/drag progress (`0.0..=1.0`).
pub const DRAWER_PROGRESS_CSS_VAR: &str = "--drawer-progress";

/// Legacy compat CSS custom property representing backdrop dim intensity (`0.0..=1.0`).
pub const DRAWER_DIM_CSS_VAR: &str = "--drawer-dim";

/// Projects a [`DrawerDirection`] onto its `data-vaul-drawer-direction` string value.
pub const fn vaul_drawer_direction_value(direction: DrawerDirection) -> &'static str {
    direction.as_str()
}

/// Builds the `data-vaul-drawer-direction` [`Attribute`] for `direction`.
pub fn vaul_drawer_direction_attr(direction: DrawerDirection) -> Attribute {
    Attribute::new(VAUL_DRAWER_DIRECTION_ATTR, direction.as_str(), None, false)
}

/// Pushes the `data-vaul-drawer-direction` [`Attribute`] into `attrs`.
pub fn push_vaul_drawer_direction_attr(attrs: &mut Vec<Attribute>, direction: DrawerDirection) {
    attrs.push(vaul_drawer_direction_attr(direction));
}

/// Builds the `--drawer-progress: {progress:.4};` inline style fragment.
pub fn drawer_progress_style_var(progress: f64) -> String {
    let clamped = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    format!("{DRAWER_PROGRESS_CSS_VAR}: {clamped:.4};")
}

/// Pushes the `--drawer-progress: {progress:.4};` inline style fragment into `style_parts`.
pub fn push_drawer_progress_var(style_parts: &mut Vec<String>, progress: f64) {
    style_parts.push(drawer_progress_style_var(progress));
}

/// Builds the `--drawer-dim: {dim:.4};` inline style fragment.
pub fn drawer_dim_style_var(dim: f64) -> String {
    let clamped = if dim.is_finite() {
        dim.clamp(0.0, 1.0)
    } else {
        0.0
    };
    format!("{DRAWER_DIM_CSS_VAR}: {clamped:.4};")
}

/// Pushes the `--drawer-dim: {dim:.4};` inline style fragment into `style_parts`.
pub fn push_drawer_dim_var(style_parts: &mut Vec<String>, dim: f64) {
    style_parts.push(drawer_dim_style_var(dim));
}
