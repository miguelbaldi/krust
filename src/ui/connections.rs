// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Connection rows in the sidebar, a libcosmic port of krust's connection
//! list: color swatch, name, connect toggler, and edit/delete actions.

use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, container, icon};
use cosmic::{Element, Theme};

use crate::app::Message;
use crate::backend::repository::KrustConnection;
use crate::fl;
use crate::ui::connection_dialog::{DEFAULT_CONNECTION_COLOR, parse_color};
use crate::ui::dialogs::{ConfirmAction, DialogKind};

/// Build the connections list for the sidebar.
pub fn view<'a>(
    connections: &'a [KrustConnection],
    connected: &'a [isize],
) -> Element<'a, Message> {
    if connections.is_empty() {
        return widget::text(fl!("connections-empty")).into();
    }

    let spacing = cosmic::theme::spacing();
    let mut column = widget::column::with_capacity(connections.len()).spacing(spacing.space_xxs);

    for connection in connections {
        let id = connection.id.unwrap_or(-1);
        let is_connected = connected.contains(&id);
        let swatch = connection
            .color
            .as_deref()
            .and_then(parse_color)
            .unwrap_or(DEFAULT_CONNECTION_COLOR);

        let row =
            widget::row::with_capacity(5)
                .spacing(spacing.space_s)
                .align_y(Alignment::Center)
                .push(
                    container(widget::space())
                        .width(Length::Fixed(12.0))
                        .height(Length::Fixed(12.0))
                        .style(move |_theme: &Theme| container::Style {
                            background: Some(swatch.into()),
                            border: cosmic::iced::Border {
                                radius: 6.0.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        }),
                )
                .push(widget::text(connection.name.as_str()).width(Length::Fill))
                .push(widget::toggler(is_connected).on_toggle(move |checked| {
                    Message::ToggleConnection {
                        id,
                        connected: checked,
                    }
                }))
                .push(widget::tooltip(
                    widget::button::icon(icon::from_name("emblem-system-symbolic").size(16))
                        .on_press(Message::OpenDialog(DialogKind::AddConnection {
                            connection: connection.id,
                        })),
                    widget::text(fl!("edit-connection")),
                    widget::tooltip::Position::Top,
                ))
                .push(widget::tooltip(
                    widget::button::icon(icon::from_name("edit-delete-symbolic").size(16))
                        .on_press(Message::OpenDialog(DialogKind::Confirm {
                            title: fl!("delete"),
                            body: fl!("confirm-delete-connection"),
                            action: ConfirmAction::DeleteConnection(id),
                        })),
                    widget::text(fl!("delete-connection")),
                    widget::tooltip::Position::Top,
                ));

        column = column.push(row);
    }

    column.into()
}
