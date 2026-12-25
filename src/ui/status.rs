// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Status tracking: records when the current operation started so its
//! completion toast can carry the elapsed duration.
//!
//! Transient status messages are emitted as libcosmic toasts by the app
//! model; there is no status row — the toast *is* the status.

use std::time::Instant;

use humanize_duration::{FormattedDuration, prelude::DurationExt};

/// Severity of a status message, mirroring krust's `StatusBarMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusMode {
    #[default]
    Info,
    // Mirrors krust's `StatusBarMode::Warning`; kept for parity even though
    // the current UI only emits Info/Error.
    #[allow(dead_code)]
    Warning,
    Error,
}

/// Start marker of the currently running operation.
#[derive(Debug, Clone, Default)]
pub struct State {
    start_marker: Option<Instant>,
}

impl State {
    pub fn new() -> Self {
        Self::default()
    }

    /// Begin an operation, replacing any previous start marker.
    pub fn start(&mut self) {
        self.start_marker = Some(Instant::now());
    }

    /// Elapsed time since [`State::start`], humanized (e.g. "1.2s"); `None`
    /// when no operation was started.
    pub fn elapsed(&self) -> Option<FormattedDuration> {
        self.start_marker
            .map(|marker| marker.elapsed().human(humanize_duration::Truncate::Millis))
    }

    /// Forget the start marker; the operation is over.
    pub fn stop(&mut self) {
        self.start_marker = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_is_none_without_start() {
        let state = State::new();
        assert!(state.elapsed().is_none());
    }

    #[test]
    fn start_then_stop_clears_elapsed() {
        let mut state = State::new();
        state.start();
        assert!(state.elapsed().is_some());
        state.stop();
        assert!(state.elapsed().is_none());
    }
}
