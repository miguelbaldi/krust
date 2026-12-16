// Copyright (c) 2024, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Status bar: loading indicator, status text, elapsed duration and a
//! warning/error banner.
//!
//! Ported from krust's `component/status_bar.rs`: the `adw::Banner` becomes a
//! container styled with the active COSMIC palette (warning / destructive
//! components) and the `gtk::Spinner` becomes
//! [`cosmic::widget::indeterminate_circular`].

use std::time::Instant;

use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, container, text};
use cosmic::{Element, Theme};
use humanize_duration::prelude::DurationExt;

/// Severity of a status message, mirroring krust's `StatusBarMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusBarMode {
    #[default]
    Info,
    // Mirrors krust's `StatusBarMode::Warning`; kept for parity even though
    // the current UI only emits Info/Error.
    #[allow(dead_code)]
    Warning,
    Error,
}

/// Status bar state. The app model holds it as `Option`: `None` while the
/// application is idle and the row is hidden.
#[derive(Debug, Clone)]
pub struct State {
    /// Whether a background operation is in progress.
    pub is_loading: bool,
    /// Current status text.
    pub text: String,
    /// Elapsed time of the last operation, e.g. "Took 150ms".
    pub duration: String,
    /// Banner to show, with its severity.
    pub banner: Option<(StatusBarMode, String)>,
    /// When the current operation started.
    start_marker: Option<Instant>,
}

impl State {
    pub fn new() -> Self {
        Self {
            is_loading: false,
            text: String::new(),
            duration: String::new(),
            banner: None,
            start_marker: None,
        }
    }

    /// krust `StatusBarMsg::Start`: begin an operation, clearing previous text.
    pub fn start(&mut self) {
        self.is_loading = true;
        self.text.clear();
        self.duration.clear();
        self.start_marker = Some(Instant::now());
    }

    /// krust `StatusBarMsg::StartWithInfo`.
    pub fn start_with_info(&mut self, text: Option<String>, mode: Option<StatusBarMode>) {
        self.is_loading = true;
        self.duration.clear();
        self.start_marker = Some(Instant::now());
        if let Some(text) = text {
            self.text = text.clone();
            self.banner = Some((mode.unwrap_or_default(), text));
        }
    }

    /// krust `StatusBarMsg::StopWithInfo`. Returns whether a banner was shown
    /// (the caller then schedules [`State::hide_banner`] after a delay).
    pub fn stop_with_info(&mut self, text: Option<String>, mode: Option<StatusBarMode>) -> bool {
        self.is_loading = false;
        let elapsed = self
            .start_marker
            .unwrap_or_else(Instant::now)
            .elapsed()
            .human(humanize_duration::Truncate::Millis);
        self.duration = format!("Took {elapsed}");
        if let Some(text) = text {
            self.text = text.clone();
            self.banner = Some((mode.unwrap_or_default(), text));
            return true;
        }
        false
    }

    /// Hide the banner (krust `StatusBarCmd::LateHide`).
    pub fn hide_banner(&mut self) {
        self.banner = None;
    }

    /// Whether the row can be hidden entirely (idle, nothing to show).
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        !self.is_loading
            && self.text.is_empty()
            && self.duration.is_empty()
            && self.banner.is_none()
    }
}

/// Render the status bar row.
pub fn view(state: &State) -> Element<'_, crate::app::Message> {
    let spacing = cosmic::theme::spacing();

    let mut row = widget::row::with_capacity(0)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center);

    if state.is_loading {
        row = row.push(widget::indeterminate_circular().size(16.0));
    }
    if !state.text.is_empty() {
        row = row.push(text(&state.text));
    }
    row = row.push(widget::space().width(Length::Fill));
    if !state.duration.is_empty() {
        row = row.push(text(&state.duration));
    }

    let mut column = widget::column::with_capacity(0)
        .spacing(spacing.space_xxs)
        .padding(spacing.space_s)
        .push(row);

    if let Some((mode, banner_text)) = &state.banner {
        let banner: Element<'_, crate::app::Message> = match mode {
            StatusBarMode::Info => text(banner_text).into(),
            StatusBarMode::Warning | StatusBarMode::Error => {
                let banner_text = match mode {
                    StatusBarMode::Error => format!("Error: {banner_text}"),
                    _ => banner_text.clone(),
                };
                widget::container(text(banner_text))
                    .padding([spacing.space_xxs, spacing.space_s])
                    .width(Length::Fill)
                    .style(move |theme: &Theme| {
                        let palette = theme.cosmic();
                        let (background, foreground) = match mode {
                            StatusBarMode::Warning => (palette.warning.base, palette.warning.on),
                            _ => (palette.destructive.base, palette.destructive.on),
                        };
                        container::Style {
                            background: Some(cosmic::iced::Color::from(background).into()),
                            text_color: Some(cosmic::iced::Color::from(foreground)),
                            ..Default::default()
                        }
                    })
                    .into()
            }
        };
        column = column.push(banner);
    }

    column.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_sets_loading_and_clears_text() {
        let mut state = State::new();
        state.text = "old".into();
        state.duration = "old".into();
        state.start();
        assert!(state.is_loading);
        assert!(state.text.is_empty());
        assert!(state.duration.is_empty());
        assert!(!state.is_empty());
    }

    #[test]
    fn stop_with_info_records_duration_and_banner() {
        let mut state = State::new();
        state.start();
        let shown = state.stop_with_info(Some("done".into()), Some(StatusBarMode::Error));
        assert!(!state.is_loading);
        assert!(shown);
        assert!(state.duration.starts_with("Took "));
        assert_eq!(state.banner, Some((StatusBarMode::Error, "done".into())));
    }

    #[test]
    fn hide_banner_clears_it_but_keeps_text() {
        let mut state = State::new();
        state.start_with_info(Some("x".into()), None);
        assert!(state.banner.is_some());
        state.hide_banner();
        assert!(state.banner.is_none());
        assert!(!state.is_empty());
    }

    #[test]
    fn fresh_state_is_empty() {
        assert!(State::new().is_empty());
    }
}
