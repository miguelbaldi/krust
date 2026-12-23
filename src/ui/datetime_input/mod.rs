// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Date, time, and combined date-time input fields.
//!
//! This module groups three conceptually related widgets that share a single
//! internal engine:
//!
//! - [`DateInput`] — a [`jiff::civil::Date`] field (`YYYY-MM-DD`) with a
//!   calendar picker popup.
//! - [`TimeInput`] — a [`jiff::civil::Time`] field (`HH:MM`, 24-hour; with
//!   optional `:SS` seconds via `show_seconds`) with an hour/minute picker
//!   popup.
//! - [`DateTimeInput`] — a [`jiff::civil::DateTime`] field
//!   (`YYYY-MM-DD HH:MM`, with optional `:SS` seconds via `show_seconds`)
//!   combining both pickers in one popup.
//!
//! All three are thin public wrappers around the same internal `Picker`
//! widget: a text field (wrapping libcosmic's built-in `text_input`) with a
//! trailing trigger that opens a popup overlay. The popup shows a calendar
//! grid, an hour/minute grid (with an optional third second column), or
//! both, depending on the internal mode. Values are carried internally as
//! [`jiff::civil::DateTime`]; the wrappers convert from/to
//! [`jiff::civil::Date`] and [`jiff::civil::Time`].
//!
//! The popup panel is styled through the shared [`Style`], [`StyleFn`], and
//! [`default`] style function exposed by this module.
//!
//! # Port attribution
//!
//! Ported from the `datetime_input` module of `iced_ui` 0.1.x (MIT licensed).
//! Adaptations for krust: `chrono` date/time types are replaced by `jiff`, and
//! iced_ui's `Theme` is replaced by `cosmic::Theme`.
//!
//! # Jiff notes
//!
//! - jiff has no leap seconds; a `:60` second is parsed as `:59`.
//! - Span arithmetic on civil types does not wrap silently: use the
//!   `checked_*` family (`checked_add` / `checked_sub`) so out-of-range
//!   results surface as `None`.
//! - The `Display` impls emit ISO-8601 with a `T` separator; use `strftime`
//!   for the `YYYY-MM-DD HH:MM` layout.

// `DateTimeInput` is wired into the cache settings dialog; `DateInput`
// and `TimeInput` are not yet attached to a screen, so the unused-item
// lints a private module's unreachable public API would raise stay
// silenced for their engines.
#![allow(dead_code)]

mod core;
mod date;
mod datetime;
mod time;

pub(crate) mod grid;
pub mod style;

// Public API surface for the widgets; `DateInput` and `TimeInput` are
// not yet wired into a screen (the per-item allow keeps the lint on
// everywhere else).
#[allow(unused_imports)]
pub use {
    date::DateInput,
    datetime::DateTimeInput,
    style::{Style, StyleFn, default},
    time::TimeInput,
};
