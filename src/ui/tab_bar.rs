// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Connection-coloured tab bars for the topics and messages pages.
//!
//! libcosmic's `segmented_button` tab bars offer no per-tab colour channel,
//! so both pages build their tab row from ordinary widgets: a dot swatch in
//! the tab's connection colour, a close button on messages tabs, and a
//! right-click "Copy topic name" menu on messages tabs. The selected tab
//! mirrors the native tab bar: a slightly darker theme background, semibold
//! accent-coloured text, and a bottom underline in the connection colour.
//! Hovering or pressing any tab adds a faded connection-colour wash.
//!
//! The underline is part of a vertical gradient in the button background
//! (the bottom [`UNDERLINE_HEIGHT`] pixels) rather than a child widget:
//! inside a shrink-wrapped button every [`Length::Fill`] resolves to its
//! content's intrinsic width (iced compresses fluid lengths there), so a
//! full-width child would collapse to nothing.

use cosmic::iced::core::border::Radius;
use cosmic::iced::core::gradient::{Gradient, Linear};
use cosmic::iced::{Alignment, Background, Color, Length, window};
use cosmic::theme;
use cosmic::widget::{self, container, icon, segmented_button};
use cosmic::{Element, Theme};

use crate::app::{MenuAction, Message};
use crate::backend::repository::KrustConnection;
use crate::fl;
use crate::ui::connection_dialog::{DEFAULT_CONNECTION_COLOR, parse_color};
use crate::ui::messages::MessagesTabKey;

/// Fixed height of a tab in pixels. The underline gradient's stop position
/// is derived from this, so change [`UNDERLINE_FROM`] with it.
const TAB_HEIGHT: f32 = 44.0;

/// Height of the active tab's underline in pixels.
const UNDERLINE_HEIGHT: f32 = 3.0;

/// Gradient offset where the underline starts (a fraction of
/// [`TAB_HEIGHT`]).
const UNDERLINE_FROM: f32 = (TAB_HEIGHT - UNDERLINE_HEIGHT) / TAB_HEIGHT;

/// Gradient offset just past [`UNDERLINE_FROM`]; the tiny gap between the
/// two stops keeps the underline edge hard (the ramp is sub-pixel).
const UNDERLINE_TO: f32 = UNDERLINE_FROM + 0.01;

/// The colour of the connection with the given id, falling back to the
/// default connection colour.
pub fn connection_color(connections: &[KrustConnection], id: isize) -> Color {
    connections
        .iter()
        .find(|connection| connection.id == Some(id))
        .and_then(|connection| connection.color.as_deref())
        .and_then(parse_color)
        .unwrap_or(DEFAULT_CONNECTION_COLOR)
}

/// The dot swatch marking a tab's connection colour.
fn swatch(color: Color) -> Element<'static, Message> {
    container(widget::space())
        .width(Length::Fixed(10.0))
        .height(Length::Fixed(10.0))
        .style(move |_theme: &Theme| container::Style {
            background: Some(color.into()),
            border: cosmic::iced::Border {
                radius: 5.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// The selected tab's background: a vertical gradient that is `wash` (the
/// theme's slightly darker neutral) above the underline and the connection
/// colour within the bottom [`UNDERLINE_HEIGHT`] pixels.
fn underline(color: Color, wash: Color) -> Background {
    Background::Gradient(Gradient::Linear(
        // Radians(PI) points top to bottom, so the stops run down the tab.
        Linear::new(std::f32::consts::PI)
            .add_stop(UNDERLINE_FROM, wash)
            .add_stop(UNDERLINE_TO, color),
    ))
}

/// The native tab bar rounds the top two corners of every tab with
/// `radius_s` and leaves the bottom square with `radius_0`, giving the
/// folder-tab shape.
fn tab_radius(radius_s: [f32; 4], radius_0: [f32; 4]) -> Radius {
    Radius::from([radius_s[0], radius_s[1], radius_0[2], radius_0[3]])
}

/// One tab: swatch, label, and optional close button on a fixed-height
/// row. The returned element carries the stable id `id_key`.
fn tab_button(
    label: &str,
    color: Color,
    active: bool,
    on_press: Message,
    id_key: String,
    close: Option<Message>,
) -> Element<'_, Message> {
    let spacing = theme::spacing();

    let mut row = widget::row::with_capacity(3)
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(swatch(color));

    // The native tab bar renders the selected item's text semibold in the
    // accent colour (`segmented_button`'s `font_active`); match that here.
    let label_text = if active {
        widget::text(label).font(cosmic::font::semibold())
    } else {
        widget::text(label).font(cosmic::font::default())
    };
    row = row.push(label_text);

    if let Some(close_msg) = close {
        row = row.push(
            widget::button::icon(icon::from_name("window-close-symbolic").size(16))
                .on_press(close_msg),
        );
    }

    // The fixed height pins the underline gradient's stop position; the
    // row is centred inside it (the button top-aligns its content).
    let content = container(row).center_y(Length::Fixed(TAB_HEIGHT));

    widget::button::custom(content)
        .class(theme::Button::Custom {
            active: Box::new(move |_focused, theme| {
                let cosmic = theme.cosmic();
                let wash = Color::from(cosmic.palette.neutral_5).scale_alpha(0.2);
                widget::button::Style {
                    background: active.then(|| underline(color, wash)),
                    text_color: active.then(|| Color::from(cosmic.accent_text_color())),
                    border_radius: tab_radius(
                        cosmic.corner_radii.radius_s,
                        cosmic.corner_radii.radius_0,
                    ),
                    ..widget::button::Style::new()
                }
            }),
            disabled: Box::new(|_theme| widget::button::Style::new()),
            hovered: Box::new(move |_focused, theme| {
                let cosmic = theme.cosmic();
                let wash = Color::from(cosmic.palette.neutral_5).scale_alpha(0.2);
                widget::button::Style {
                    background: Some(if active {
                        underline(color, wash)
                    } else {
                        Background::Color(color.scale_alpha(0.08))
                    }),
                    overlay: active.then(|| Background::Color(color.scale_alpha(0.08))),
                    text_color: active.then(|| Color::from(cosmic.accent_text_color())),
                    border_radius: tab_radius(
                        cosmic.corner_radii.radius_s,
                        cosmic.corner_radii.radius_0,
                    ),
                    ..widget::button::Style::new()
                }
            }),
            pressed: Box::new(move |_focused, theme| {
                let cosmic = theme.cosmic();
                let wash = Color::from(cosmic.palette.neutral_5).scale_alpha(0.2);
                widget::button::Style {
                    background: Some(if active {
                        underline(color, wash)
                    } else {
                        Background::Color(color.scale_alpha(0.15))
                    }),
                    overlay: active.then(|| Background::Color(color.scale_alpha(0.15))),
                    text_color: active.then(|| Color::from(cosmic.accent_text_color())),
                    border_radius: tab_radius(
                        cosmic.corner_radii.radius_s,
                        cosmic.corner_radii.radius_0,
                    ),
                    ..widget::button::Style::new()
                }
            }),
        })
        .on_press(on_press)
        .id(widget::Id::new(id_key))
        .padding([
            0.0,
            f32::from(spacing.space_s),
            0.0,
            f32::from(spacing.space_s),
        ])
        .into()
}

/// The topics page's tab bar: one tab per connection, coloured by that
/// connection's colour.
pub fn topics_bar<'a>(
    model: &'a segmented_button::SingleSelectModel,
    connections: &[KrustConnection],
) -> Element<'a, Message> {
    let entities: Vec<_> = model.iter().collect();

    // Tabs sit flush against each other, like the native tab bar.
    let mut row = widget::row::with_capacity(entities.len());

    for entity in entities {
        let connection_id = model.data::<isize>(entity).copied().unwrap_or(-1);
        row = row.push(tab_button(
            model.text(entity).unwrap_or(""),
            connection_color(connections, connection_id),
            model.is_active(entity),
            Message::TopicsTabActivate(entity),
            format!("krust-topics-tab-{connection_id}"),
            None,
        ));
    }

    widget::scrollable::horizontal(row).into()
}

/// The messages page's tab bar: one tab per open topic, coloured by the
/// topic's connection's colour, with close buttons and a right-click
/// "Copy topic name" menu.
pub fn messages_bar<'a>(
    model: &'a segmented_button::SingleSelectModel,
    connections: &[KrustConnection],
    window_id: Option<window::Id>,
) -> Element<'a, Message> {
    let entities: Vec<_> = model.iter().collect();

    // Tabs sit flush against each other, like the native tab bar.
    let mut row = widget::row::with_capacity(entities.len());

    for entity in entities {
        let Some(key) = model.data::<MessagesTabKey>(entity) else {
            continue;
        };

        let tab = tab_button(
            model.text(entity).unwrap_or(""),
            connection_color(connections, key.connection_id),
            model.is_active(entity),
            Message::MessagesTabActivate(entity),
            format!(
                "krust-messages-tab-{}-{}",
                key.connection_id, key.topic_name
            ),
            Some(Message::MessagesTabClose(entity)),
        );

        let mut tab_menu = widget::context_menu(
            tab,
            Some(widget::menu::items(
                &std::collections::HashMap::new(),
                vec![widget::menu::Item::Button(
                    fl!("copy-topic-name"),
                    None,
                    MenuAction::CopyTopicName,
                )],
            )),
        )
        .on_open(Message::MessagesTabContext(entity))
        // Native Wayland popups position under the cursor; the in-app
        // overlay would misplace the menu.
        .on_surface_action(Message::Surface);
        if let Some(id) = window_id {
            tab_menu = tab_menu.window_id(id);
        }

        row = row.push(tab_menu);
    }

    widget::scrollable::horizontal(row).into()
}
