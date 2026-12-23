// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Create topic dialog: name, partition count and replica count. Port of
//! krust's create topic dialog.

use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget;

use crate::app::Message;
use crate::backend::kafka::CreateTopicRequest;
use crate::fl;

/// State of the create topic dialog form.
pub struct CreateTopicForm {
    /// Topic name.
    pub name: String,
    /// Number of partitions (1..=1000).
    pub partitions: f64,
    /// Number of replicas (1..=50).
    pub replicas: f64,
}

impl CreateTopicForm {
    /// A fresh form with sane defaults.
    pub fn new() -> Self {
        Self {
            name: String::new(),
            partitions: 1.0,
            replicas: 1.0,
        }
    }

    /// Build the broker request; `None` when the name is empty.
    pub fn request(&self) -> Option<CreateTopicRequest> {
        let name = self.name.trim();
        if name.is_empty() {
            return None;
        }
        Some(CreateTopicRequest {
            name: name.to_string(),
            partition_count: self.partitions as u16,
            replica_count: self.replicas as u8,
        })
    }
}

/// Messages emitted by the create topic dialog's controls.
#[derive(Debug, Clone)]
pub enum CreateTopicFormMessage {
    /// The name field changed.
    Name(String),
    /// The partition count spin button changed.
    Partitions(f64),
    /// The replica count spin button changed.
    Replicas(f64),
    /// The create button was pressed.
    Create,
}

/// Fraction of the main-window width the create-topic dialog occupies.
const WIDTH_RATIO: f32 = 0.4;

/// Dialog element built from the current form state.
///
/// `window_width` is the current main-window width in pixels; the dialog
/// takes [`WIDTH_RATIO`] of it and re-lays out as the window resizes.
pub fn view(form: &CreateTopicForm, window_width: f32) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();

    let controls = widget::column::with_capacity(3)
        .spacing(spacing.space_s)
        .push(
            widget::text_input(fl!("name"), &form.name)
                .on_input(|v| Message::CreateTopicForm(CreateTopicFormMessage::Name(v))),
        )
        .push(
            widget::row::with_capacity(2)
                .spacing(spacing.space_s)
                .align_y(Alignment::Center)
                .push(widget::text(fl!("partition-count")))
                .push(widget::spin_button(
                    form.partitions.to_string(),
                    fl!("partition-count"),
                    form.partitions,
                    1.0,
                    1.0,
                    1000.0,
                    |value| Message::CreateTopicForm(CreateTopicFormMessage::Partitions(value)),
                )),
        )
        .push(
            widget::row::with_capacity(2)
                .spacing(spacing.space_s)
                .align_y(Alignment::Center)
                .push(widget::text(fl!("replica-count")))
                .push(widget::spin_button(
                    form.replicas.to_string(),
                    fl!("replica-count"),
                    form.replicas,
                    1.0,
                    1.0,
                    50.0,
                    |value| Message::CreateTopicForm(CreateTopicFormMessage::Replicas(value)),
                )),
        );

    widget::dialog()
        .title(fl!("create-topic"))
        .width(Length::Fixed((window_width * WIDTH_RATIO).round()))
        .control(controls)
        .primary_action(
            widget::button::suggested(fl!("create"))
                .on_press(Message::CreateTopicForm(CreateTopicFormMessage::Create)),
        )
        .secondary_action(widget::button::text(fl!("cancel")).on_press(Message::CloseDialog))
        .into()
}
