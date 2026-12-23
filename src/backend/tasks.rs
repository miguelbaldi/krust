// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Task tracking and UI event broadcasting.
//!
//! Replaces the relm4 `MessageBroker`s of the GTK version: backend code emits
//! [`TaskEvent`]s on a global tokio broadcast channel; the UI subscribes once
//! in `AppModel::subscription` and drives the task manager, status bar and
//! topic/message tab refreshes from there.

use std::sync::LazyLock;

use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskVariant {
    FetchMessages,
    SendMessages,
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: String,
    pub variant: TaskVariant,
    pub name: Option<String>,
    pub token: Option<CancellationToken>,
}

impl Task {
    pub fn new(
        variant: TaskVariant,
        name: Option<String>,
        token: Option<CancellationToken>,
    ) -> Self {
        let id = Uuid::new_v4().to_string();
        Self {
            id,
            variant,
            name,
            token,
        }
    }
}

#[derive(Debug, Clone)]
pub enum TaskEvent {
    AddTask(Task),
    Progress {
        id: String,
        fraction: f64,
    },
    RemoveTask {
        id: String,
    },
    RefreshTopicTab {
        connection_id: isize,
        topic_name: String,
    },
}

pub static TASK_EVENTS: LazyLock<broadcast::Sender<TaskEvent>> =
    LazyLock::new(|| broadcast::channel(256).0);

pub fn emit(event: TaskEvent) {
    let _ = TASK_EVENTS.send(event);
}

/// Emit a [`TaskEvent::Progress`] only when `fraction` has advanced by at
/// least 1 % from the last value emitted for this task (`*last`); the terminal
/// `1.0` always passes. `last` is caller-held throttle state and must start at
/// `f64::NEG_INFINITY`.
///
/// Hot per-message loops (live fetch, cache write, send, paged read) would
/// otherwise emit one event per message and flood the broadcast channel: the
/// UI subscription then lags and drops thousands of events, so the progress
/// bar only moves once the task has already finished.
pub fn emit_progress_throttled(id: &str, fraction: f64, last: &mut f64) {
    if fraction >= 1.0 || fraction - *last >= 0.01 {
        *last = fraction;
        emit(TaskEvent::Progress {
            id: id.to_string(),
            fraction,
        });
    }
}
