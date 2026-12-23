// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Styling for the popup panel shared by [`DateInput`], [`TimeInput`], and
//! [`DateTimeInput`].
//!
//! The text field part of those widgets reuses libcosmic's `text_input`
//! styling; this module only styles the floating picker panel and carries the
//! field's [`Variant`] and [`Roundness`] configuration.
//!
//! [`DateInput`]: crate::ui::datetime_input::DateInput
//! [`TimeInput`]: crate::ui::datetime_input::TimeInput
//! [`DateTimeInput`]: crate::ui::datetime_input::DateTimeInput

use cosmic::Theme;
use cosmic::cosmic_theme::palette::Srgba;
use cosmic::iced::{Background, Border, Color};

/// The visual variant of the input field.
///
/// Mirrors iced_ui's `text_input::style::Variant`: an [`Outlined`](Variant::Outlined)
/// field draws a border that thickens on focus, while a [`Filled`](Variant::Filled)
/// field uses a tonal background.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Variant {
    /// Bordered field on a transparent background. The default.
    #[default]
    Outlined,
    /// Field on a tonal component background.
    Filled,
}

/// Corner roundness override for the popup panel and field.
///
/// [`Sx`](Roundness::Sx) scales the theme's base (small) corner radius;
/// [`Px`](Roundness::Px) is an absolute radius in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Roundness {
    /// Scaled by the theme's base corner radius.
    Sx(f32),
    /// Absolute radius in logical pixels.
    Px(f32),
}

/// The appearance of the picker popup panel.
#[derive(Debug, Clone, Copy)]
pub struct Style {
    /// Background of the popup panel.
    pub popup_background: Background,
    /// Border around the popup panel.
    pub popup_border: Border,
    /// Color of the month/year title and the navigation chevrons.
    pub title_color: Color,
    /// Color of the weekday header labels and section labels.
    pub label_color: Color,
    /// Text color of a regular, selectable cell.
    pub cell_text_color: Color,
    /// Text color of muted cells (days outside the view month or outside the
    /// allowed range).
    pub cell_muted_color: Color,
    /// Background of the cell currently under the cursor.
    pub cell_hover_background: Background,
    /// Background of the selected cell.
    pub selected_background: Background,
    /// Text color of the selected cell.
    pub selected_text_color: Color,
    /// Border color of the cell marking today's date.
    pub today_border_color: Color,
    /// Color of the hour/minute column scrollbar thumbs.
    pub scrollbar_thumb: Color,
    /// Corner radius of cell highlights.
    pub cell_radius: f32,
}

/// A function that resolves the popup [`Style`] from a theme.
pub type StyleFn<'a> = Box<dyn Fn(&Theme) -> Style + 'a>;

/// Converts a cosmic-theme `Srgba` into an iced [`Color`].
fn iced_col(color: Srgba) -> Color {
    color.into()
}

/// Returns `color` with its alpha multiplied by `mult`, as an iced [`Color`].
pub(crate) fn faded(color: Srgba, mult: f32) -> Color {
    let mut out = Color::from(color);
    out.a *= mult;
    out
}

/// The default popup style derived from the active cosmic theme.
pub fn default(theme: &Theme) -> Style {
    let cosmic = theme.cosmic();
    let background = cosmic.background(false);
    let radius = cosmic.corner_radii.radius_s[0];

    Style {
        popup_background: Background::Color(iced_col(background.base)),
        popup_border: Border {
            color: iced_col(background.component.border),
            width: 1.0,
            radius: radius.into(),
        },
        title_color: iced_col(background.on),
        label_color: faded(background.on, 0.6),
        cell_text_color: iced_col(background.on),
        cell_muted_color: faded(background.on, 0.6),
        cell_hover_background: Background::Color(iced_col(background.component.hover)),
        selected_background: Background::Color(iced_col(cosmic.accent.base)),
        selected_text_color: iced_col(cosmic.accent.on),
        today_border_color: iced_col(cosmic.accent.base),
        scrollbar_thumb: faded(background.on, 0.6),
        cell_radius: radius * 0.5,
    }
}
