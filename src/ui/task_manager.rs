// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Background task list with progress bars and cancel buttons.
//!
//! Ported from krust's `component/task_manager.rs`: the GTK list of task rows
//! becomes a column of labeled progress bars.

use cosmic::Element;
use cosmic::iced::Length;
use cosmic::iced::alignment::Alignment;
use cosmic::widget::{self, icon};

use crate::app::Message;
use crate::backend::tasks::{Task, TaskVariant};

/// A background task and its progress.
pub struct TaskState {
    /// The task itself.
    pub task: Task,
    /// Progress fraction in `[0.0, 1.0]`.
    pub fraction: f64,
    /// Whether the task has completed.
    pub done: bool,
}

impl TaskState {
    pub fn new(task: Task) -> Self {
        Self {
            task,
            fraction: 0.0,
            done: false,
        }
    }

    /// krust task_manager labels: "Fetching …" / "Sending messages to …",
    /// switched to a done form once the task finishes.
    pub fn label(&self) -> String {
        let name = self.task.name.as_deref().unwrap_or_default();
        match self.task.variant {
            TaskVariant::FetchMessages if self.done => "Fetching done!".to_string(),
            TaskVariant::FetchMessages => format!("Fetching {name}"),
            TaskVariant::SendMessages if self.done => "Sending done!".to_string(),
            TaskVariant::SendMessages => format!("Sending messages to {name}"),
        }
    }
}

/// Render the task list section of the sidebar. Returns an empty column when
/// there are no tasks.
pub fn view(tasks: &[TaskState], show_tasks: bool) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();
    let mut column = widget::column::with_capacity(0).spacing(spacing.space_xs);

    if tasks.is_empty() {
        return column.into();
    }

    if show_tasks {
        for state in tasks {
            let mut row = widget::row::with_capacity(0)
                .spacing(spacing.space_s)
                .align_y(Alignment::Center);
            row = row.push(widget::text(state.label()).width(Length::Fill));
            if state.task.token.is_some() && !state.done {
                row = row.push(
                    widget::button::icon(icon::from_name("media-playback-stop-symbolic").size(16))
                        .on_press(Message::TaskCancel {
                            id: state.task.id.clone(),
                        }),
                );
            }
            column = column
                .push(row)
                .push(widget::determinate_linear(state.fraction as f32).width(Length::Fill));
        }
    }

    column = column.push(
        widget::row::with_capacity(2)
            .spacing(spacing.space_s)
            .push(widget::space().width(Length::Fill))
            .push(
                widget::button::icon(icon::from_name("process-working-symbolic").size(16))
                    .on_press(Message::ToggleTasks),
            ),
    );

    column.into()
}
