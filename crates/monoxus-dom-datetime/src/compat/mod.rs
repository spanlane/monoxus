//! Internal Monoxus compatibility projections over [`ui_sdk`].
//!
//! All modules here are `[KEEP-MONOXUS-BRAND]`: Monoxus/Radix/Bits attribute or CSS custom
//! property projections that stay inside `monoxus` rather than leaking into `ui-sdk`.

#![allow(unused_imports, dead_code)]

pub(crate) mod calendar;
pub(crate) mod range_calendar;
