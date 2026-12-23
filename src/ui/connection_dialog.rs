// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Add/edit connection dialog, a libcosmic port of krust's `ConnectionPage`.

use cosmic::Element;
use cosmic::iced::{Alignment, Color, Length};
use cosmic::widget::color_picker::{ColorPickerModel, ColorPickerUpdate};
use cosmic::widget::{self};

use crate::app::Message;
use crate::backend::repository::{KrustConnection, KrustConnectionSecurityType};
use crate::fl;

/// Default connection color, matching krust's `rgb(183, 243, 155)`.
pub const DEFAULT_CONNECTION_COLOR: Color =
    Color::from_rgb(183.0 / 255.0, 243.0 / 255.0, 155.0 / 255.0);

/// Editable state of the connection dialog.
pub struct ConnectionForm {
    /// Id of the connection being edited; `None` for a new connection.
    pub id: Option<isize>,
    pub name: String,
    pub brokers_list: String,
    pub security_type: KrustConnectionSecurityType,
    pub sasl_mechanism: String,
    pub sasl_username: String,
    /// Real SASL password; legacy rows that only carry an encrypted hash
    /// start empty and need one password re-entry.
    pub sasl_password: String,
    /// Whether the SASL password field is masked.
    pub sasl_password_hidden: bool,
    pub color_picker: ColorPickerModel,
    pub timeout: f64,
}

impl ConnectionForm {
    /// Initialize from an existing connection, or with defaults for a new one.
    pub fn new(connection: Option<&KrustConnection>) -> Self {
        let color = connection
            .and_then(|c| c.color.as_deref())
            .and_then(parse_color)
            .unwrap_or(DEFAULT_CONNECTION_COLOR);
        Self {
            id: connection.and_then(|c| c.id),
            name: connection.map(|c| c.name.clone()).unwrap_or_default(),
            brokers_list: connection
                .map(|c| c.brokers_list.clone())
                .unwrap_or_default(),
            security_type: connection
                .map(|c| c.security_type.clone())
                .unwrap_or_default(),
            sasl_mechanism: connection
                .and_then(|c| c.sasl_mechanism.clone())
                .unwrap_or_default(),
            sasl_username: connection
                .and_then(|c| c.sasl_username.clone())
                .unwrap_or_default(),
            sasl_password: connection
                .and_then(|c| c.sasl_password.clone())
                .unwrap_or_default(),
            sasl_password_hidden: true,
            color_picker: ColorPickerModel::new(
                fl!("color-hex"),
                fl!("color-rgb"),
                Some(DEFAULT_CONNECTION_COLOR),
                Some(color),
            ),
            timeout: connection
                .and_then(|c| c.timeout)
                .map(|t| t as f64)
                .unwrap_or_default(),
        }
    }

    /// Build the connection to save; empty optional fields become `None`
    /// and a timeout below one second is dropped, as in krust.
    pub fn connection(&self) -> KrustConnection {
        let color = self
            .color_picker
            .get_applied_color()
            .unwrap_or(DEFAULT_CONNECTION_COLOR);
        let timeout = if self.timeout < 1.0 {
            None
        } else {
            Some(self.timeout as isize)
        };
        KrustConnection {
            id: self.id,
            name: self.name.clone(),
            brokers_list: self.brokers_list.clone(),
            security_type: self.security_type.clone(),
            sasl_mechanism: optional(self.sasl_mechanism.trim()),
            sasl_username: optional(self.sasl_username.trim()),
            sasl_password: optional(&self.sasl_password),
            color: Some(color_to_string(color)),
            timeout,
        }
    }
}

/// Messages from the connection dialog's controls.
#[derive(Debug, Clone)]
pub enum ConnectionFormMessage {
    Name(String),
    Brokers(String),
    SecurityType(usize),
    SaslMechanism(String),
    SaslUsername(String),
    SaslPassword(String),
    ToggleSaslPasswordVisible,
    Timeout(f64),
    Color(ColorPickerUpdate),
    Save,
}

/// Fraction of the main-window width the connection dialog occupies.
const WIDTH_RATIO: f32 = 0.45;

/// Dialog element built from the current form state.
///
/// `window_width` is the current main-window width in pixels; the dialog
/// takes [`WIDTH_RATIO`] of it and re-lays out as the window resizes.
pub fn view(form: &ConnectionForm, window_width: f32) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();

    let mut controls = widget::column::with_capacity(9)
        .spacing(spacing.space_s)
        .push(
            widget::text_input(fl!("name"), &form.name)
                .on_input(|v| Message::ConnectionForm(ConnectionFormMessage::Name(v))),
        )
        .push(
            widget::text_input(fl!("brokers"), &form.brokers_list)
                .on_input(|v| Message::ConnectionForm(ConnectionFormMessage::Brokers(v))),
        );

    // Security type selector.
    let selections: Vec<String> = KrustConnectionSecurityType::VALUES
        .iter()
        .map(|v| v.to_string())
        .collect();
    let selected = KrustConnectionSecurityType::VALUES
        .iter()
        .position(|v| *v == form.security_type);
    controls = controls.push(
        widget::row::with_capacity(2)
            .spacing(spacing.space_s)
            .align_y(Alignment::Center)
            .push(widget::text(fl!("security-type")))
            .push(widget::dropdown(selections, selected, |idx| {
                Message::ConnectionForm(ConnectionFormMessage::SecurityType(idx))
            })),
    );

    // SASL fields are only relevant for the SASL security type.
    if form.security_type == KrustConnectionSecurityType::SASL_PLAINTEXT {
        controls = controls
            .push(
                widget::text_input(fl!("sasl-mechanism"), &form.sasl_mechanism)
                    .on_input(|v| Message::ConnectionForm(ConnectionFormMessage::SaslMechanism(v))),
            )
            .push(
                widget::text_input(fl!("sasl-username"), &form.sasl_username)
                    .on_input(|v| Message::ConnectionForm(ConnectionFormMessage::SaslUsername(v))),
            )
            .push(
                widget::secure_input(
                    fl!("sasl-password"),
                    &form.sasl_password,
                    Some(Message::ConnectionForm(
                        ConnectionFormMessage::ToggleSaslPasswordVisible,
                    )),
                    form.sasl_password_hidden,
                )
                .on_input(|v| Message::ConnectionForm(ConnectionFormMessage::SaslPassword(v))),
            );
    }

    // Connection color.
    controls = controls.push(
        widget::row::with_capacity(2)
            .spacing(spacing.space_s)
            .align_y(Alignment::Center)
            .push(widget::text(fl!("color")))
            .push(form.color_picker.picker_button(
                |update| Message::ConnectionForm(ConnectionFormMessage::Color(update)),
                None,
            )),
    );
    if form.color_picker.get_is_active() {
        controls = controls.push(form.color_picker.builder(connection_color_update).build(
            fl!("color-recent"),
            fl!("color-copy"),
            fl!("color-copied"),
        ));
    }

    // Connection timeout in seconds.
    controls = controls.push(
        widget::row::with_capacity(2)
            .spacing(spacing.space_s)
            .align_y(Alignment::Center)
            .push(widget::text(fl!("timeout")))
            .push(widget::spin_button(
                form.timeout.to_string(),
                fl!("timeout"),
                form.timeout,
                10.0,
                0.0,
                1800.0,
                |value| Message::ConnectionForm(ConnectionFormMessage::Timeout(value)),
            )),
    );

    widget::dialog()
        .title(fl!("connection"))
        .width(Length::Fixed((window_width * WIDTH_RATIO).round()))
        .control(controls)
        .primary_action(
            widget::button::suggested(fl!("save"))
                .on_press(Message::ConnectionForm(ConnectionFormMessage::Save)),
        )
        .secondary_action(widget::button::text(fl!("cancel")).on_press(Message::CloseDialog))
        .into()
}

/// Color picker updates need a plain function pointer for the builder.
fn connection_color_update(update: ColorPickerUpdate) -> Message {
    Message::ConnectionForm(ConnectionFormMessage::Color(update))
}

/// Empty strings are stored as `None`, as in krust.
fn optional(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

/// Parse a color string the way krust stores them: `rgb(...)`/`rgba(...)`
/// with either 0-255 integers or 0.0-1.0 floats (a decimal point marks the
/// float scale), or `#rrggbb`.
pub fn parse_color(text: &str) -> Option<Color> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        return Some(Color::from_rgb(
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
        ));
    }
    let body = text.strip_prefix("rgb")?;
    // Accept both `rgb(...)` and `rgba(...)`.
    let body = body.strip_prefix('a').unwrap_or(body);
    let inner = body.strip_prefix('(')?.strip_suffix(')')?;
    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    let values: Vec<f64> = parts
        .iter()
        .map(|p| p.parse().ok())
        .collect::<Option<Vec<_>>>()?;
    let float_scale = parts.iter().any(|p| p.contains('.'));
    let scale = |v: f64| {
        if float_scale {
            v as f32
        } else {
            (v / 255.0) as f32
        }
    };
    match values.len() {
        3 => Some(Color::from_rgb(
            scale(values[0]),
            scale(values[1]),
            scale(values[2]),
        )),
        // Alpha is always a 0.0-1.0 float, as in gdk's RGBA strings.
        4 => Some(Color::from_rgba(
            scale(values[0]),
            scale(values[1]),
            scale(values[2]),
            values[3] as f32,
        )),
        _ => None,
    }
}

/// Serialize a color the way krust stores it: `rgb(r, g, b)` with 0-255
/// integers (or `rgba(...)` when transparent).
pub fn color_to_string(color: Color) -> String {
    let r = (color.r * 255.0).round() as u8;
    let g = (color.g * 255.0).round() as u8;
    let b = (color.b * 255.0).round() as u8;
    if color.a < 1.0 {
        format!("rgba({r}, {g}, {b}, {})", color.a)
    } else {
        format!("rgb({r}, {g}, {b})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_krust_default_color() {
        let color = parse_color("rgb(183, 243, 155)").expect("valid color");
        assert!((color.r - 183.0 / 255.0).abs() < 0.01);
        assert!((color.g - 243.0 / 255.0).abs() < 0.01);
        assert!((color.b - 155.0 / 255.0).abs() < 0.01);
        assert!((color.a - 1.0).abs() < 0.01);
    }

    #[test]
    fn parses_float_scale_color() {
        let color = parse_color("rgba(0.5, 0.25, 0.0, 0.75)").expect("valid color");
        assert!((color.r - 0.5).abs() < 0.01);
        assert!((color.a - 0.75).abs() < 0.01);
    }

    #[test]
    fn parses_hex_color() {
        let color = parse_color("#ff8000").expect("valid color");
        assert!((color.r - 1.0).abs() < 0.01);
        assert!((color.g - 128.0 / 255.0).abs() < 0.01);
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_color("not a color").is_none());
        assert!(parse_color("rgb(1, 2)").is_none());
    }

    #[test]
    fn round_trips_through_string() {
        let color = parse_color("rgb(183, 243, 155)").expect("valid color");
        let text = color_to_string(color);
        assert_eq!(text, "rgb(183, 243, 155)");
        let reparsed = parse_color(&text).expect("valid color");
        assert!((reparsed.r - color.r).abs() < 0.01);
    }
}
