// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Send messages dialog: compose and send one or many messages to a topic.
//! Port of krust's `messages_send_dialog.rs` onto libcosmic.

use std::fmt;

use cosmic::Element;
use cosmic::iced::Length;
use cosmic::widget::{self, text_editor};
use rand::Rng;

use crate::app::Message;
use crate::backend::repository::{KrustConnection, KrustHeader, KrustMessage};
use crate::fl;

/// The per-line format used in multiple-messages mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MultiFormat {
    /// Each line is a key.
    Key,
    /// Each line is a value.
    Value,
    /// Each line is `key<separator>value`.
    #[default]
    KeyValue,
}

impl MultiFormat {
    /// All formats, in dropdown order.
    pub fn all() -> Vec<Self> {
        vec![Self::KeyValue, Self::Key, Self::Value]
    }
}

impl fmt::Display for MultiFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Key => fl!("format-key"),
            Self::Value => fl!("format-value"),
            Self::KeyValue => fl!("format-key-value"),
        };
        f.write_str(&label)
    }
}

/// State of the send messages dialog form.
pub struct SendForm {
    /// Target connection.
    pub connection: KrustConnection,
    /// Target topic name.
    pub topic_name: String,
    /// Real partition ids of the topic (loaded asynchronously on open).
    pub partition_ids: Vec<i32>,
    /// Dropdown labels: `[Random, By key, <partition id>...]`.
    pub partition_options: Vec<String>,
    /// Index into `partition_options`.
    pub partition_selected: usize,
    /// Multiple-messages mode.
    pub is_multiple: bool,
    /// Per-line format (multiple mode).
    pub multi_format: MultiFormat,
    /// Key/value separator (multiple mode, KeyValue format).
    pub separator: String,
    /// Headers attached to every sent message.
    pub headers: Vec<KrustHeader>,
    /// Pending header name input.
    pub header_name: String,
    /// Pending header value input.
    pub header_value: String,
    /// The key editor (single mode).
    pub key_content: text_editor::Content<cosmic::Renderer>,
    /// The message editor (single value, or one entry per line in multi mode).
    pub value_content: text_editor::Content<cosmic::Renderer>,
}

impl SendForm {
    /// A fresh form for `connection` / `topic_name`.
    pub fn new(connection: KrustConnection, topic_name: String) -> Self {
        Self {
            connection,
            topic_name,
            partition_ids: Vec::new(),
            partition_options: vec![fl!("partition-random"), fl!("partition-by-key")],
            partition_selected: 0,
            is_multiple: false,
            multi_format: MultiFormat::default(),
            separator: ",".to_string(),
            headers: Vec::new(),
            header_name: String::new(),
            header_value: String::new(),
            key_content: text_editor::Content::new(),
            value_content: text_editor::Content::new(),
        }
    }

    /// Replace the partition list after the async fetch (krust `SetPartitions`).
    pub fn set_partitions(&mut self, ids: Vec<i32>) {
        self.partition_ids = ids.clone();
        self.partition_options = {
            let mut options = vec![fl!("partition-random"), fl!("partition-by-key")];
            options.extend(ids.iter().map(|id| id.to_string()));
            options
        };
        // Default to the first real partition, or Random when there are none.
        self.partition_selected = if ids.is_empty() { 0 } else { 2 };
    }
}

/// Messages emitted by the send dialog's controls.
#[derive(Debug, Clone)]
pub enum SendFormMessage {
    /// The partition dropdown changed.
    PartitionSelected(usize),
    /// The multiple toggler changed.
    ToggleMultiple(bool),
    /// The format dropdown changed.
    MultiFormatSet(usize),
    /// The key/value separator changed.
    Separator(String),
    /// The header name input changed.
    HeaderName(String),
    /// The header value input changed.
    HeaderValue(String),
    /// Add the pending header to the list.
    AddHeader,
    /// Remove the header at `index`.
    RemoveHeader(usize),
    /// The key text editor produced an edit action (single mode).
    KeyEdited(text_editor::Action),
    /// The message text editor produced an edit action.
    ValueEdited(text_editor::Action),
    /// The send button was pressed.
    Send,
}

/// The partition a message is sent to, derived from the dropdown selection.
/// Index 0 = Random, 1 = By key (None), 2+ = fixed partition id.
pub fn partition_for_send(form: &SendForm) -> Option<i32> {
    match form.partition_selected {
        0 => {
            if form.partition_ids.is_empty() {
                Some(0)
            } else {
                let idx = rand::thread_rng().gen_range(0..form.partition_ids.len());
                Some(form.partition_ids[idx])
            }
        }
        1 => None,
        index => form.partition_ids.get(index - 2).copied(),
    }
}

/// Build the messages to send from the current form (krust send logic).
pub fn build_messages(form: &SendForm) -> Vec<KrustMessage> {
    let partition = partition_for_send(form);
    let headers = form.headers.clone();

    if form.is_multiple {
        let pairs: Vec<(String, String)> = match form.multi_format {
            MultiFormat::Key => form
                .key_content
                .text()
                .lines()
                .map(|line| (line.to_string(), String::new()))
                .collect(),
            MultiFormat::Value => form
                .value_content
                .text()
                .lines()
                .map(|line| (String::new(), line.to_string()))
                .collect(),
            MultiFormat::KeyValue => {
                let separator = if form.separator.trim().is_empty() {
                    ","
                } else {
                    form.separator.as_str()
                };
                form.value_content
                    .text()
                    .lines()
                    .map(|line| {
                        let parts: Vec<&str> = line.splitn(2, separator).collect();
                        if parts.len() == 2 {
                            (parts[0].to_string(), parts[1].to_string())
                        } else {
                            (String::new(), String::new())
                        }
                    })
                    .collect()
            }
        };
        pairs
            .into_iter()
            .map(|(key, value)| KrustMessage {
                partition,
                offset: 0,
                key: Some(key),
                value,
                timestamp: None,
                headers: headers.clone(),
            })
            .collect()
    } else {
        let key = form.key_content.text();
        let value = form.value_content.text();
        if value.trim().is_empty() {
            return Vec::new();
        }
        let key = if key.trim().is_empty() {
            None
        } else {
            Some(key)
        };
        vec![KrustMessage {
            partition,
            offset: 0,
            key,
            value,
            timestamp: None,
            headers,
        }]
    }
}

/// Fraction of the main-window width the send-messages dialog occupies.
const WIDTH_RATIO: f32 = 0.6;

/// Dialog element built from the current form state.
///
/// `window_width` is the current main-window width in pixels; the dialog
/// takes [`WIDTH_RATIO`] of it and re-lays out as the window resizes.
pub fn view(form: &SendForm, window_width: f32) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();

    let partition = widget::row::with_capacity(2)
        .spacing(spacing.space_s)
        .align_y(cosmic::iced::Alignment::Center)
        .push(widget::text(fl!("partition")))
        .push(widget::dropdown(
            form.partition_options.clone(),
            Some(form.partition_selected),
            |index| Message::SendForm(SendFormMessage::PartitionSelected(index)),
        ));

    let multiple = widget::row::with_capacity(2)
        .spacing(spacing.space_xs)
        .align_y(cosmic::iced::Alignment::Center)
        .push(
            widget::toggler(form.is_multiple)
                .on_toggle(|value| Message::SendForm(SendFormMessage::ToggleMultiple(value))),
        )
        .push(widget::text(fl!("multiple")));

    let mut controls = widget::column::with_capacity(8)
        .spacing(spacing.space_s)
        .push(partition)
        .push(multiple);

    if form.is_multiple {
        let format_labels: Vec<String> = MultiFormat::all()
            .iter()
            .map(|format| format.to_string())
            .collect();
        let format_index = MultiFormat::all()
            .iter()
            .position(|format| *format == form.multi_format)
            .unwrap_or(0);
        controls = controls.push(
            widget::row::with_capacity(2)
                .spacing(spacing.space_s)
                .align_y(cosmic::iced::Alignment::Center)
                .push(widget::text(fl!("format")))
                .push(widget::dropdown(
                    format_labels,
                    Some(format_index),
                    |index| Message::SendForm(SendFormMessage::MultiFormatSet(index)),
                )),
        );

        if form.multi_format == MultiFormat::KeyValue {
            controls = controls.push(
                widget::row::with_capacity(2)
                    .spacing(spacing.space_s)
                    .align_y(cosmic::iced::Alignment::Center)
                    .push(widget::text(fl!("key-value-separator")))
                    .push(
                        widget::text_input(fl!("key-value-separator"), &form.separator)
                            .on_input(|value| Message::SendForm(SendFormMessage::Separator(value)))
                            .width(Length::Fixed(80.0)),
                    ),
            );
        }
    }

    // Headers editor: name + value inputs, Add button, and the current list.
    let mut headers_column = widget::column::with_capacity(form.headers.len() + 2)
        .spacing(spacing.space_xs)
        .push(
            widget::row::with_capacity(3)
                .spacing(spacing.space_xs)
                .align_y(cosmic::iced::Alignment::Center)
                .push(
                    widget::text_input(fl!("header-name"), &form.header_name)
                        .on_input(|value| Message::SendForm(SendFormMessage::HeaderName(value))),
                )
                .push(
                    widget::text_input(fl!("header-value"), &form.header_value)
                        .on_input(|value| Message::SendForm(SendFormMessage::HeaderValue(value))),
                )
                .push(
                    widget::button::standard(fl!("add"))
                        .on_press(Message::SendForm(SendFormMessage::AddHeader)),
                ),
        );
    for (index, header) in form.headers.iter().enumerate() {
        headers_column = headers_column.push(
            widget::row::with_capacity(2)
                .spacing(spacing.space_xs)
                .align_y(cosmic::iced::Alignment::Center)
                .push(widget::text(format!(
                    "{}: {}",
                    header.key,
                    header.value.as_deref().unwrap_or("")
                )))
                .push(
                    widget::button::destructive(fl!("remove"))
                        .on_press(Message::SendForm(SendFormMessage::RemoveHeader(index))),
                ),
        );
    }
    controls = controls
        .push(widget::text::caption_heading(fl!("headers")))
        .push(headers_column);

    if !form.is_multiple {
        controls = controls
            .push(widget::text::caption_heading(fl!("key")))
            .push(
                text_editor::text_editor(&form.key_content)
                    .on_action(|action| Message::SendForm(SendFormMessage::KeyEdited(action)))
                    .height(Length::Fixed(80.0)),
            );
    }

    let message_label = if form.is_multiple {
        fl!("messages-one-per-line")
    } else {
        fl!("message")
    };
    controls = controls
        .push(widget::text::caption_heading(message_label))
        .push(
            text_editor::text_editor(&form.value_content)
                .on_action(|action| Message::SendForm(SendFormMessage::ValueEdited(action)))
                .height(Length::Fixed(160.0)),
        );

    widget::dialog()
        .title(fl!("add-messages"))
        .width(Length::Fixed((window_width * WIDTH_RATIO).round()))
        .control(controls)
        .primary_action(
            widget::button::destructive(fl!("send"))
                .on_press(Message::SendForm(SendFormMessage::Send)),
        )
        .secondary_action(widget::button::text(fl!("cancel")).on_press(Message::CloseDialog))
        .into()
}
