// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Cache settings dialog: inspect a topic and configure how its messages are
//! cached (page size and fetch mode). Port of krust's
//! `messages_cache_settings_dialog.rs` onto libcosmic.

use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, icon};
use jiff::{
    Timestamp, ZonedDateTime,
    civil::{DateTime, Time},
    tz::TimeZone,
};

use crate::app::Message;
use crate::backend::repository::{FetchMode, KrustConnection, KrustTopic};
use crate::fl;
use crate::ui::datetime_input::DateTimeInput;
use crate::ui::messages::AVAILABLE_PAGE_SIZES;

/// Default "messages per partition" for the oldest/newest fetch modes.
const DEFAULT_MESSAGES_PER_PARTITION: f64 = 10000.0;
/// Fetch modes in dropdown order.
pub const FETCH_MODES: [FetchMode; 4] = [
    FetchMode::All,
    FetchMode::Head,
    FetchMode::Tail,
    FetchMode::FromTimestamp,
];

/// State of the cache settings dialog form.
pub struct CacheSettingsForm {
    /// Target connection.
    pub connection: KrustConnection,
    /// Target topic.
    pub topic: KrustTopic,
    /// Selected default page size (index into `AVAILABLE_PAGE_SIZES`).
    pub page_size_index: usize,
    /// Selected fetch mode.
    pub fetch_mode: FetchMode,
    /// Messages per partition (oldest/newest modes).
    pub fetch_count: f64,
    /// From date/time (from date/time mode).
    pub date_time: DateTime,
    /// Topic messages count shown in the status group (refreshable).
    pub status_count: Option<isize>,
    /// Topic partitions count shown in the status group (refreshable).
    pub status_partitions: Option<usize>,
}

impl CacheSettingsForm {
    /// A fresh form for `connection` / `topic`, seeded from its cached settings.
    pub fn new(connection: KrustConnection, topic: KrustTopic) -> Self {
        let cache = topic.cached.clone();
        let page_size_index = cache
            .as_ref()
            .map(|c| c.default_page_size as usize)
            .unwrap_or(0)
            .min(AVAILABLE_PAGE_SIZES.len() - 1);
        let fetch_mode = cache.as_ref().map(|c| c.fetch_mode).unwrap_or_default();

        let date_time = if fetch_mode == FetchMode::FromTimestamp {
            let millis = cache
                .as_ref()
                .and_then(|c| c.fetch_value)
                .unwrap_or_default();
            Timestamp::from_millisecond(millis)
                .ok()
                .map(|ts| ts.to_zoned_datetime(TimeZone::system()).datetime())
                .unwrap_or_else(today_midnight)
        } else {
            today_midnight()
        };

        let status_count = topic.total;
        // The partitions carried by the topic are often empty (the
        // repository does not store them); the async count refresh on
        // dialog open fills in the real value, mirroring krust's
        // Show/RefreshTopicMessagesCounter flow.
        let status_partitions = (!topic.partitions.is_empty()).then_some(topic.partitions.len());
        Self {
            connection,
            topic,
            page_size_index,
            fetch_mode,
            fetch_count: DEFAULT_MESSAGES_PER_PARTITION,
            date_time,
            status_count,
            status_partitions,
        }
    }
}

/// Messages emitted by the cache settings dialog's controls.
#[derive(Debug, Clone)]
pub enum CacheSettingsFormMessage {
    /// The default page size dropdown changed.
    PageSizeSet(usize),
    /// The fetch mode dropdown changed.
    FetchModeSet(usize),
    /// The messages-per-partition spin button changed.
    FetchCount(f64),
    /// The from date/time input changed.
    DateTimeChanged(DateTime),
    /// Refresh the topic messages count.
    RefreshCount,
    /// Copy the topic name to the clipboard.
    CopyName,
    /// Copy the partition count to the clipboard.
    CopyPartitions,
    /// Copy the messages count to the clipboard.
    CopyCount,
    /// The apply button was pressed.
    Apply,
}

/// Compute the `fetch_value` stored in the cache from the current form.
pub fn fetch_value(form: &CacheSettingsForm) -> Option<i64> {
    match form.fetch_mode {
        FetchMode::All => None,
        FetchMode::Head | FetchMode::Tail => Some(form.fetch_count as i64),
        FetchMode::FromTimestamp => form
            .date_time
            .to_zoned_datetime(TimeZone::system())
            .ok()
            .map(|zoned| zoned.timestamp().as_millisecond()),
    }
}

/// A small icon button with a top tooltip.
fn icon_button(name: &str, tooltip: String, on_press: Message) -> Element<'_, Message> {
    widget::tooltip(
        widget::button::icon(icon::from_name(name).size(16)).on_press(on_press),
        widget::text(tooltip),
        widget::tooltip::Position::Top,
    )
    .into()
}

/// Fraction of the main-window width the cache-settings dialog occupies.
const WIDTH_RATIO: f32 = 0.55;

/// Dialog element built from the current form state.
///
/// `window_width` is the current main-window width in pixels; the dialog
/// takes [`WIDTH_RATIO`] of it and re-lays out as the window resizes.
pub fn view(form: &CacheSettingsForm, window_width: f32) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();

    // --- Status group -----------------------------------------------------
    let status_name = widget::row::with_capacity(3)
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("status-topic-name")).width(Length::Fill))
        .push(widget::text(form.topic.name.clone()))
        .push(icon_button(
            "edit-copy-symbolic",
            fl!("copy-value"),
            Message::CacheSettingsForm(CacheSettingsFormMessage::CopyName),
        ));

    let status_partitions = widget::row::with_capacity(3)
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("status-topic-partitions")).width(Length::Fill))
        .push(widget::text(
            form.status_partitions
                .map(|count| count.to_string())
                .unwrap_or_default(),
        ))
        .push(icon_button(
            "edit-copy-symbolic",
            fl!("copy-value"),
            Message::CacheSettingsForm(CacheSettingsFormMessage::CopyPartitions),
        ));

    let status_count = widget::row::with_capacity(4)
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("status-topic-messages-count")).width(Length::Fill))
        .push(widget::text(
            form.status_count
                .map(|count| count.to_string())
                .unwrap_or_default(),
        ))
        .push(icon_button(
            "media-playlist-repeat-symbolic",
            fl!("refresh-value"),
            Message::CacheSettingsForm(CacheSettingsFormMessage::RefreshCount),
        ))
        .push(icon_button(
            "edit-copy-symbolic",
            fl!("copy-value"),
            Message::CacheSettingsForm(CacheSettingsFormMessage::CopyCount),
        ));

    let status_group = widget::column::with_capacity(4)
        .spacing(spacing.space_xs)
        .push(widget::text::heading(fl!("status")))
        .push(status_name)
        .push(status_partitions)
        .push(status_count);

    // --- Settings group ---------------------------------------------------
    let page_size_labels: Vec<String> = AVAILABLE_PAGE_SIZES
        .iter()
        .map(|size| size.to_string())
        .collect();
    let page_size = widget::row::with_capacity(2)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("default-page-size")).width(Length::Fill))
        .push(widget::dropdown(
            page_size_labels,
            Some(form.page_size_index),
            |index| Message::CacheSettingsForm(CacheSettingsFormMessage::PageSizeSet(index)),
        ));

    let fetch_mode_labels: Vec<String> = FETCH_MODES.iter().map(|mode| mode.to_string()).collect();
    let fetch_mode_index = FETCH_MODES
        .iter()
        .position(|mode| *mode == form.fetch_mode)
        .unwrap_or(0);
    let fetch_mode = widget::row::with_capacity(2)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("fetch-mode")).width(Length::Fill))
        .push(widget::dropdown(
            fetch_mode_labels,
            Some(fetch_mode_index),
            |index| Message::CacheSettingsForm(CacheSettingsFormMessage::FetchModeSet(index)),
        ));

    let mut settings = widget::column::with_capacity(5)
        .spacing(spacing.space_s)
        .push(widget::text::heading(fl!("settings")))
        .push(page_size)
        .push(fetch_mode);

    match form.fetch_mode {
        FetchMode::Head | FetchMode::Tail => {
            settings = settings.push(
                widget::row::with_capacity(2)
                    .spacing(spacing.space_s)
                    .align_y(Alignment::Center)
                    .push(widget::text(fl!("messages-per-partition")).width(Length::Fill))
                    .push(widget::spin_button(
                        form.fetch_count.to_string(),
                        fl!("messages-per-partition"),
                        form.fetch_count,
                        1000.0,
                        1.0,
                        500000.0,
                        |value| {
                            Message::CacheSettingsForm(CacheSettingsFormMessage::FetchCount(value))
                        },
                    )),
            );
        }
        FetchMode::FromTimestamp => {
            settings = settings.push(
                widget::row::with_capacity(2)
                    .spacing(spacing.space_s)
                    .align_y(Alignment::Center)
                    .push(widget::text(fl!("from-date")).width(Length::Fill))
                    .push(
                        DateTimeInput::new(form.date_time)
                            .show_seconds(true)
                            .on_change(|value| {
                                Message::CacheSettingsForm(
                                    CacheSettingsFormMessage::DateTimeChanged(value),
                                )
                            }),
                    ),
            );
        }
        FetchMode::All => {}
    }

    let apply = widget::button::suggested(fl!("apply"))
        .on_press(Message::CacheSettingsForm(CacheSettingsFormMessage::Apply));

    let controls = widget::column::with_capacity(2)
        .spacing(spacing.space_l)
        .push(status_group)
        .push(settings)
        .push(apply);

    widget::dialog()
        .title(fl!("cache"))
        .width(Length::Fixed((window_width * WIDTH_RATIO).round()))
        .control(controls)
        .secondary_action(widget::button::text(fl!("cancel")).on_press(Message::CloseDialog))
        .into()
}

/// Today's date at midnight (local time): the default from date/time.
fn today_midnight() -> DateTime {
    Time::MIN.to_datetime(ZonedDateTime::now().date())
}
