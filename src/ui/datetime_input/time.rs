// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! A time input field with an hour/minute picker popup.
//!
//! [`TimeInput`] is a controlled text field for a [`Time`] using the
//! 24-hour `HH:MM` format, or `HH:MM:SS` when
//! [`show_seconds`](TimeInput::show_seconds) is enabled. The trailing
//! clock trigger opens a popup with scrollable hour and minute columns
//! (plus a second column when seconds are shown); the value can also be
//! edited by typing (including minutes that are not on the configured
//! [`minute_step`](TimeInput::minute_step)).

use std::ops::RangeInclusive;

use jiff::civil::{Date, Time};

use cosmic::{
    iced::{Element, Length},
    theme::Theme,
};

use super::core::{Mode, Picker};
use super::style::{Roundness, Style, Variant};

/// The fixed dummy date carried alongside time-only values.
fn dummy_date() -> Date {
    Date::new(1970, 1, 1).expect("valid epoch date")
}

/// A time input field with an hour/minute picker popup.
///
/// The consumer holds a [`Time`] value and receives a new one through
/// [`on_change`](Self::on_change) whenever a valid time is typed or
/// picked from the popup. Seconds are shown and edited only when
/// [`show_seconds`](Self::show_seconds) is enabled; without it the
/// `HH:MM` format applies and incoming seconds are ignored in the
/// display.
pub struct TimeInput<'a, Message> {
    inner: Picker<'a, Message>,
}

impl<'a, Message> TimeInput<'a, Message> {
    /// Creates a new time input displaying the given time.
    pub fn new(value: Time) -> Self {
        Self {
            inner: Picker::new(Mode::Time, value.to_datetime(dummy_date())),
        }
    }

    /// Sets the handler called when the time changes.
    pub fn on_change(mut self, f: impl Fn(Time) -> Message + 'a) -> Self {
        self.inner = self.inner.on_change(Box::new(move |dt| f(dt.time())));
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
    /// When enabled, the field uses the `HH:MM:SS` format and the popup
    /// gains a third scrollable column of seconds (00–59). Typed values
    /// that omit `:SS` are accepted as `:00`. The default field width grows
    /// to fit the longer format unless `.width()` is set explicitly.
    pub fn show_seconds(mut self, show: bool) -> Self {
        self.inner = self.inner.show_seconds(show);
        self
    }

    /// Restricts the selectable times to the given inclusive range.
    ///
    /// Typed and picked values are clamped to the range on commit.
    pub fn range(mut self, range: RangeInclusive<Time>) -> Self {
        let start = *range.start();
        let end = *range.end();
        self.inner = self
            .inner
            .min(start.to_datetime(dummy_date()))
            .max(end.to_datetime(dummy_date()));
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

impl<'a, Message> From<TimeInput<'a, Message>> for Element<'a, Message, Theme>
where
    Message: Clone + 'a,
{
    fn from(input: TimeInput<'a, Message>) -> Self {
        Element::new(input.inner)
    }
}
