// Copyright (c) 2024, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Settings dialog: application-wide preferences. Port of krust's
//! `settings_dialog.rs` onto libcosmic. Every change is persisted immediately
//! (krust semantics), so the dialog reads the live [`Settings`] directly and
//! needs no separate form state.

use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget;

use crate::app::Message;
use crate::backend::settings::{AppTheme, MESSAGE_COLUMNS, MessagesSortOrder, Settings};
use crate::fl;

/// Fraction of the main-window width the settings dialog occupies.
const WIDTH_RATIO: f32 = 0.55;

/// Dialog element built from the current settings.
///
/// `window_width` is the current main-window width in pixels; the dialog
/// takes [`WIDTH_RATIO`] of it and re-lays out as the window resizes.
pub fn view(settings: &Settings, window_width: f32) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();

    // Theme (applies immediately; System follows the desktop).
    let theme_index = match settings.theme {
        AppTheme::System => 0,
        AppTheme::Dark => 1,
        AppTheme::Light => 2,
    };
    let theme_labels: Vec<String> = vec![fl!("match-desktop"), fl!("dark"), fl!("light")];
    let theme = widget::row::with_capacity(2)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("theme")).width(Length::Fill))
        .push(widget::dropdown(
            theme_labels,
            Some(theme_index),
            Message::SettingsTheme,
        ));

    // Consumer threads (restart-required).
    let threads = widget::row::with_capacity(3)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(
            widget::column::with_capacity(2)
                .push(widget::text(fl!("consumer-threads")))
                .push(widget::text::caption(fl!("threads-restart-note"))),
        )
        .push(widget::text("").width(Length::Fill))
        .push(widget::spin_button(
            settings.threads_number.to_string(),
            fl!("consumer-threads"),
            settings.threads_number as f64,
            1.0,
            1.0,
            50.0,
            Message::SettingsThreads,
        ));

    // Connection timeout (seconds).
    let timeout = widget::row::with_capacity(2)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("connection-timeout")).width(Length::Fill))
        .push(widget::spin_button(
            settings.default_connection_timeout.to_string(),
            fl!("connection-timeout"),
            settings.default_connection_timeout as f64,
            5.0,
            5.0,
            1800.0,
            Message::SettingsTimeout,
        ));

    // Full timestamp toggler.
    let full_timestamp = widget::row::with_capacity(2)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("full-timestamp")).width(Length::Fill))
        .push(
            widget::toggler(settings.is_full_timestamp).on_toggle(Message::SettingsFullTimestamp),
        );

    // Sort column.
    let sort_column_index = MESSAGE_COLUMNS
        .iter()
        .position(|column| *column == settings.messages_sort_column)
        .unwrap_or(0);
    let sort_column_labels: Vec<String> = MESSAGE_COLUMNS
        .iter()
        .map(|column| column.to_string())
        .collect();
    let sort_column = widget::row::with_capacity(2)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("sort-column")).width(Length::Fill))
        .push(widget::dropdown(
            sort_column_labels,
            Some(sort_column_index),
            Message::SettingsSortColumn,
        ));

    // Sort order.
    let sort_order_index = MessagesSortOrder::VALUES
        .iter()
        .position(|order| order.to_string() == settings.messages_sort_column_order)
        .unwrap_or(0);
    let sort_order_labels: Vec<String> = MessagesSortOrder::VALUES
        .iter()
        .map(|order| order.to_string())
        .collect();
    let sort_order = widget::row::with_capacity(2)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("sort-order")).width(Length::Fill))
        .push(widget::dropdown(
            sort_order_labels,
            Some(sort_order_index),
            Message::SettingsSortOrder,
        ));

    // Cache location (folder chosen via the native file chooser).
    let cache_location = widget::column::with_capacity(2)
        .spacing(spacing.space_xs)
        .push(widget::text(fl!("cache-location")))
        .push(
            widget::row::with_capacity(2)
                .spacing(spacing.space_s)
                .align_y(Alignment::Center)
                .push(widget::text(settings.cache_dir.as_str()).width(Length::Fill))
                .push(
                    widget::button::standard(fl!("choose-folder"))
                        .on_press(Message::SettingsChooseCacheDir),
                ),
        );

    let controls = widget::column::with_capacity(7)
        .spacing(spacing.space_s)
        .push(theme)
        .push(threads)
        .push(timeout)
        .push(full_timestamp)
        .push(sort_column)
        .push(sort_order)
        .push(cache_location);

    widget::dialog()
        .title(fl!("settings"))
        .width(Length::Fixed((window_width * WIDTH_RATIO).round()))
        .control(controls)
        .primary_action(widget::button::suggested(fl!("ok")).on_press(Message::CloseDialog))
        .into()
}
