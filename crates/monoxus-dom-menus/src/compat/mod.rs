//! Internal Monoxus compatibility projections over [`ui_sdk`].
//!
//! All modules here are `[KEEP-MONOXUS-BRAND]`: Monoxus/Radix/Bits attribute or CSS custom
//! property projections that stay inside `monoxus` rather than leaking into `ui-sdk`.

#![allow(unused_imports, dead_code)]

pub(crate) mod command;
pub(crate) mod context_menu;
pub(crate) mod dropdown_menu;
pub(crate) mod menu;
pub(crate) mod menubar;
