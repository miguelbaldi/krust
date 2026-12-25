// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Dialog kinds owned by the app model, rendered by
//! [`crate::app::AppModel::dialog`].

use std::collections::HashMap;

use cosmic::Element;
use cosmic::iced::Length;
use cosmic::widget::{self, icon, menu};

use crate::app::{MenuAction, Message};
use crate::fl;

/// A dialog shown in the center of the application window.
#[derive(Debug, Clone)]
pub enum DialogKind {
    /// Keyboard shortcuts reference.
    Shortcuts,
    /// Application settings (real content lands in Phase 7).
    Settings,
    /// Add or edit a connection; `None` means a new connection. Rendered by
    /// [`crate::app::AppModel::dialog`] because it needs the form state.
    AddConnection { connection: Option<isize> },
    /// Create topic; rendered by [`crate::app::AppModel::dialog`] because it
    /// needs the form state.
    CreateTopic,
    /// Send messages; rendered by [`crate::app::AppModel::dialog`] because it
    /// needs the form state.
    SendMessages,
    /// Cache settings; rendered by [`crate::app::AppModel::dialog`] because it
    /// needs the form state.
    CacheSettings,
    /// Cache manager (real content lands in Phase 7).
    CacheManager,
    /// Error alert dismissed with a single button.
    Error(String),
    /// Confirmation alert with a destructive primary action.
    Confirm {
        title: String,
        body: String,
        action: ConfirmAction,
    },
}

/// An action confirmed through [`DialogKind::Confirm`].
#[derive(Debug, Clone)]
pub enum ConfirmAction {
    /// Delete the connection with the given id.
    DeleteConnection(isize),
    /// Delete the named topic of the given connection.
    DeleteTopic { connection_id: isize, name: String },
    /// Destroy the cache of the named topic of the given connection.
    DestroyCache {
        connection_id: isize,
        topic_name: String,
    },
}

/// Fraction of the main-window width the keyboard-shortcuts dialog occupies.
const SHORTCUTS_WIDTH_RATIO: f32 = 0.45;
/// Fraction of the main-window width the error dialog occupies.
const ERROR_WIDTH_RATIO: f32 = 0.35;
/// Fraction of the main-window width the confirmation dialog occupies.
const CONFIRM_WIDTH_RATIO: f32 = 0.35;

/// Build the dialog element for the given kind.
///
/// `window_width` is the current main-window width in pixels; each dialog
/// kind takes its own fraction of it and re-lays out as the window resizes.
pub fn element<'a>(
    kind: &'a DialogKind,
    key_binds: &'a HashMap<menu::KeyBind, MenuAction>,
    window_width: f32,
) -> Element<'a, Message> {
    let spacing = cosmic::theme::spacing();

    match kind {
        DialogKind::Shortcuts => {
            let mut rows = widget::column::with_capacity(0).spacing(spacing.space_xxs);
            let mut binds: Vec<_> = key_binds.iter().collect();
            binds.sort_by_key(|(bind, _)| *bind);
            for (bind, action) in binds {
                rows = rows.push(
                    widget::row::with_capacity(2)
                        .spacing(spacing.space_s)
                        .push(widget::text(shortcut_label(action)).width(Length::Fill))
                        .push(widget::text(bind.to_string())),
                );
            }
            widget::dialog()
                .title(fl!("keyboard"))
                .width(Length::Fixed(
                    (window_width * SHORTCUTS_WIDTH_RATIO).round(),
                ))
                .control(rows)
                .primary_action(ok_button())
                .into()
        }
        DialogKind::Error(text) => widget::dialog()
            .title(fl!("error"))
            .width(Length::Fixed((window_width * ERROR_WIDTH_RATIO).round()))
            .body(text.clone())
            .icon(icon::from_name("dialog-error-symbolic").size(64))
            .primary_action(ok_button())
            .into(),
        DialogKind::Confirm {
            title,
            body,
            action,
        } => widget::dialog()
            .title(title.clone())
            .width(Length::Fixed((window_width * CONFIRM_WIDTH_RATIO).round()))
            .body(body.clone())
            .icon(icon::from_name("dialog-warning-symbolic").size(64))
            .primary_action(
                widget::button::destructive(fl!("delete"))
                    .on_press(Message::ConfirmAction(action.clone())),
            )
            .secondary_action(widget::button::text(fl!("cancel")).on_press(Message::CloseDialog))
            .into(),
        // Placeholders replaced with real content in Phase 7.
        DialogKind::Settings => pending_dialog(fl!("settings")),
        // Intercepted by AppModel::dialog, which owns the form state.
        DialogKind::AddConnection { .. } => pending_dialog(fl!("add-connection")),
        DialogKind::CreateTopic => pending_dialog(fl!("create-topic")),
        DialogKind::SendMessages => pending_dialog(fl!("add-messages")),
        DialogKind::CacheSettings => pending_dialog(fl!("cache")),
        DialogKind::CacheManager => pending_dialog(fl!("cache-manager")),
    }
}

fn pending_dialog(title: String) -> Element<'static, Message> {
    widget::dialog()
        .title(title)
        .body(fl!("dialog-pending"))
        .primary_action(ok_button())
        .into()
}

fn ok_button() -> Element<'static, Message> {
    widget::button::suggested(fl!("ok"))
        .on_press(Message::CloseDialog)
        .into()
}

/// Human-readable label for a menu action (shortcuts dialog).
fn shortcut_label(action: &MenuAction) -> String {
    match action {
        MenuAction::Settings => fl!("settings"),
        MenuAction::AddConnection => fl!("add-connection"),
        MenuAction::CacheManager => fl!("cache-manager"),
        MenuAction::Shortcuts => fl!("keyboard"),
        MenuAction::About => fl!("about"),
        MenuAction::CopyViewerValue => fl!("copy"),
        MenuAction::CopyTopicName => fl!("copy-topic-name"),
        MenuAction::ToggleTopicFavourite => fl!("toggle-favourite"),
        MenuAction::SelectAll => fl!("select-all"),
        MenuAction::Quit => fl!("quit"),
    }
}
