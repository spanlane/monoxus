//! Headless stacked notification primitive (`monoxus::toast`) aligned with Base UI `Toast`.
//!
//! Provides composable notification parts (`ToastProvider`, `ToastPortal`, `ToastViewport`,
//! `ToastPositioner`, `ToastArrow`, `ToastRoot`, `ToastContent`, `ToastTitle`, `ToastDescription`,
//! `ToastAction`, `ToastClose`),
//! first-class [`ToastManager`] (`create_toast_manager()`, `use_toast_manager()`), imperative
//! queue dispatch (`toast::*`), live border-box height measurement (`ResizeObserver`), hover/focus
//! stack expansion, timer pause/resume (including symmetric `window` blur/focus and document
//! visibility occlusion), W3C pointer-capture swipe gestures with non-passive `touchmove`, and
//! `F6` toggle-in/toggle-back + `Escape` keyboard navigation across Web (`wasm32`) and Blitz
//! Native substrates.
//!
//! Opt-in Sonner/Radix compatibility attributes (`data-sonner-toaster`, `data-sonner-toast`,
//! `data-radix-toast-announce-exclude`, `--front-toast-height`, `--offset`, `--scale`,
//! `--toasts-before`, `--swipe-amount-{x,y}`) are isolated strictly under
//! `monoxus::compat::toast`.

pub mod components;
pub mod hotkey;
pub mod runtime;
pub mod state;
pub mod types;

pub use ui_sdk::toast::{attrs, gesture, layout};
pub use ui_sdk::toast::{attrs::*, gesture::*, layout::*};

pub use self::components::*;
pub use self::hotkey::*;
pub use self::runtime::*;
pub use self::state::*;
pub use self::types::*;

pub use self::{
    ToastAction as Action, ToastActionProps as ActionProps, ToastArrow as Arrow,
    ToastArrowProps as ArrowProps, ToastClose as Close, ToastCloseProps as CloseProps,
    ToastContent as Content, ToastContentProps as ContentProps, ToastDescription as Description,
    ToastDescriptionProps as DescriptionProps, ToastPortal as Portal, ToastPortalProps as PortalProps,
    ToastPositioner as Positioner, ToastPositionerProps as PositionerProps,
    ToastProvider as Provider, ToastProviderProps as ProviderProps, ToastRoot as Root,
    ToastRootProps as RootProps, ToastTitle as Title, ToastTitleProps as TitleProps,
    ToastViewport as Viewport, ToastViewportProps as ViewportProps,
};
