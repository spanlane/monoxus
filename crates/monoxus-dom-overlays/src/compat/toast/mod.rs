//! Public opt-in Sonner/Radix compatibility boundary for `monoxus::toast`.
//!
//! `[KEEP-MONOXUS-BRAND]` Default Base UI `monoxus::toast` primitives emit zero
//! `data-sonner-*` or `data-radix-*` attributes. Consumers requiring Sonner parity
//! (such as `shadcn-dioxus::ui::sonner`) opt in explicitly via [`SonnerCompat`],
//! [`sonner_default_toast_config`], or the attribute projection helpers in [`attrs`].

use dioxus::prelude::*;

pub mod attrs;
pub use ui_sdk::toast::{gesture, layout, state};
pub mod types;

pub use self::{attrs::*, gesture::*, layout::*, state::*, types::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SonnerCompatContext;

/// Returns `true` when rendering inside an opt-in [`SonnerCompat`] boundary.
#[inline]
pub fn is_sonner_compat_active() -> bool {
    try_use_context::<SonnerCompatContext>().is_some()
}

/// Properties for [`SonnerCompat`].
#[derive(Props, Clone, PartialEq)]
pub struct SonnerCompatProps {
    pub children: Element,
}

/// Opt-in compatibility boundary enabling Sonner/Radix DOM elements (`<ol>` / `<li>`),
/// `data-sonner-toaster` / `data-sonner-toast` / `data-radix-toast-announce-exclude` attributes,
/// `--front-toast-height` / `--offset` / `--scale` / `--toasts-before` / `--swipe-amount-{x,y}`
/// CSS custom properties, and `ToastAction` auto-dismiss defaults for descendant toast parts.
///
/// Base UI `monoxus::toast` components rendered outside [`SonnerCompat`] emit zero
/// `data-sonner-*` or `data-radix-*` attributes.
#[component]
pub fn SonnerCompat(props: SonnerCompatProps) -> Element {
    use_context_provider(|| SonnerCompatContext);
    rsx! {
        {props.children}
    }
}
