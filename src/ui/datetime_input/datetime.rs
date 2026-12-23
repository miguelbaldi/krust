// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! A combined date-and-time input field with a picker popup.
//!
//! [`DateTimeInput`] is a controlled text field for a [`DateTime`] using
//! the `YYYY-MM-DD HH:MM` format, or `YYYY-MM-DD HH:MM:SS` when
//! [`show_seconds`](DateTimeInput::show_seconds) is enabled. The trailing
//! trigger opens a single popup combining a month calendar with
//! scrollable hour and minute columns (plus a second column when seconds
//! are shown); the value can also be edited by typing.

use std::ops::RangeInclusive;

use jiff::civil::{Date, DateTime};

use cosmic::{
    iced::{Element, Length},
    theme::Theme,
};

use super::core::{Mode, Picker};
use super::style::{Roundness, Style, Variant};

/// A combined date-and-time input field with a picker popup.
///
/// The consumer holds a [`DateTime`] value and receives a new one
/// through [`on_change`](Self::on_change) whenever a valid date-time is
/// typed or picked from the popup. Seconds are shown and edited only
/// when [`show_seconds`](Self::show_seconds) is enabled; without it the
/// `YYYY-MM-DD HH:MM` format applies and incoming seconds are ignored in
/// the display.
pub struct DateTimeInput<'a, Message> {
    inner: Picker<'a, Message>,
}

impl<'a, Message> DateTimeInput<'a, Message> {
    /// Creates a new date-time input displaying the given value.
    pub fn new(value: DateTime) -> Self {
        Self {
            inner: Picker::new(Mode::DateTime, value),
        }
    }

    /// Sets the handler called when the date-time changes.
    pub fn on_change(mut self, f: impl Fn(DateTime) -> Message + 'a) -> Self {
        self.inner = self.inner.on_change(Box::new(f));
        self
    }

    /// Restricts the selectable values to the given inclusive range.
    ///
    /// Days fully outside the range are disabled in the popup calendar,
    /// and typed or picked values are clamped on commit.
    pub fn range(mut self, range: RangeInclusive<DateTime>) -> Self {
        self.inner = self.inner.min(*range.start()).max(*range.end());
        self
    }

    /// Overrides the date marked as "today" in the popup calendar.
    ///
    /// By default the system's local date is used. Override it when the
    /// application has its own notion of the current date (or for
    /// deterministic tests).
    pub fn today(mut self, today: Date) -> Self {
        self.inner = self.inner.today(today);
        self
    }

    /// Sets the step between the minutes offered in the popup's minute
    /// column (default: `1`).
    ///
    /// The step is clamped to `1..=59`. Off-step minutes can still be
    /// entered by typing.
    pub fn minute_step(mut self, step: u32) -> Self {
        self.inner = self.inner.minute_step(step);
        self
    }

    /// Shows and edits seconds (default: `false`).
    ///
    /// When enabled, the field uses the `YYYY-MM-DD HH:MM:SS` date-time
    /// format and the popup gains a third scrollable column of seconds
    /// (00–59). Typed values that omit `:SS` are accepted as `:00`. The
    /// default field width grows to fit the longer format unless
    /// `.width()` is set explicitly.
    pub fn show_seconds(mut self, show: bool) -> Self {
        self.inner = self.inner.show_seconds(show);
        self
    }

    /// Sets the width of the input.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.inner = self.inner.width(width.into());
        self
    }

    /// Sets the visual variant (outlined or filled).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.inner = self.inner.variant(variant);
        self
    }

    /// Overrides the corner roundness of the input field, bypassing the
    /// theme's default for this widget. Accepts a
    /// [`Roundness`](super::style::Roundness) token.
    pub fn roundness(mut self, roundness: Roundness) -> Self {
        self.inner = self.inner.roundness(roundness);
        self
    }

    /// Sets the style of the picker popup.
    pub fn style(mut self, style: impl Fn(&Theme) -> Style + 'a) -> Self {
        self.inner = self.inner.style(Box::new(style));
        self
    }
}

impl<'a, Message> From<DateTimeInput<'a, Message>> for Element<'a, Message, Theme>
where
    Message: Clone + 'a,
{
    fn from(input: DateTimeInput<'a, Message>) -> Self {
        Element::new(input.inner)
    }
}
