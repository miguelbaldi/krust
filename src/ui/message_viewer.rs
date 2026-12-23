// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Message viewer: a Value / Header segmented control over the selected
//! message. The value pane is a read-only syntax-highlighted text box (JSON is
//! pretty-printed) with in-viewer search; the header pane lists headers with a
//! copy button.

use std::sync::Mutex;

use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::theme;
use cosmic::widget::{self};
use cosmic_text::{Cursor, Edit, Selection, SyntaxEditor};

use crate::app::{MenuAction, Message};
use crate::fl;
use crate::ui::messages::MessagesTabState;
use crate::ui::text_box;

/// The viewer pane currently shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewerMode {
    /// The message value.
    Value,
    /// The message headers.
    Header,
}

/// Build the viewer for the active messages tab.
pub fn view(state: &MessagesTabState) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();
    let mode = state
        .viewer_tabs
        .active_data::<ViewerMode>()
        .copied()
        .unwrap_or(ViewerMode::Value);

    let segments = widget::segmented_button::horizontal(&state.viewer_tabs)
        .style(theme::SegmentedButton::NavBar)
        .button_height(32)
        .button_padding([16, 10, 16, 10])
        .button_spacing(8)
        .spacing(8)
        .on_activate(Message::MessagesViewerMode);

    let mut column = widget::column::with_capacity(3).spacing(spacing.space_xs);
    column = column.push(segments);

    let content: Element<Message> = match mode {
        ViewerMode::Value => match state.viewer.as_ref() {
            Some(_) => {
                column = column.push(
                    widget::flex_row(vec![
                        widget::text_input::search_input(fl!("search-value"), &state.viewer_search)
                            .on_input(Message::MessagesViewerSearch)
                            .on_submit(|_| Message::MessagesViewerSearchNext)
                            // Clearing the query is an input of the empty string.
                            .on_clear(Message::MessagesViewerSearch(String::new()))
                            .width(Length::Fill)
                            .into(),
                        widget::button::standard(fl!("copy"))
                            .on_press(Message::MessagesViewerCopyValue)
                            .into(),
                    ])
                    .spacing(spacing.space_xs)
                    .justify_items(Alignment::Center)
                    .width(Length::Fill),
                );
                widget::context_menu(
                    text_box::text_box(&state.viewer_editor, text_box::viewer_metrics())
                        .line_numbers(),
                    Some(widget::menu::items(
                        &std::collections::HashMap::new(),
                        vec![widget::menu::Item::Button(
                            fl!("copy"),
                            None,
                            MenuAction::CopyViewerValue,
                        )],
                    )),
                )
                .into()
            }
            None => widget::text::caption(fl!("no-message-selected")).into(),
        },
        ViewerMode::Header => widget::scrollable(header_pane(state))
            .height(Length::Fill)
            .into(),
    };

    column
        .push(content)
        .height(Length::FillPortion(2))
        .width(Length::Fill)
        .into()
}

/// Move the viewer cursor to the next case-insensitive match of `query`,
/// highlighting it. Wraps once around the buffer; clears the selection when
/// nothing matches. Ported from cosmic-edit's ViEditor search.
pub fn search_next(editor: &Mutex<SyntaxEditor<'static, 'static>>, query: &str) {
    if query.is_empty() {
        return;
    }

    // Escape so the query matches verbatim (case-insensitively).
    let Ok(regex) = regex::RegexBuilder::new(&regex::escape(query))
        .case_insensitive(true)
        .build()
    else {
        return;
    };

    let mut editor = editor.lock().unwrap();
    let mut cursor = editor.cursor();
    let start_line = cursor.line;
    let current_selection = editor.selection();
    let mut wrapped = false;

    while cursor.line < editor.with_buffer(|buffer| buffer.lines.len()) {
        if let Some((start, end)) = editor.with_buffer(|buffer| {
            regex
                .find_iter(buffer.lines[cursor.line].text())
                .filter_map(|m| {
                    if cursor.line != start_line
                        || m.start() > cursor.index
                        || (m.start() == cursor.index && current_selection == Selection::None)
                        || (m.start() < cursor.index && wrapped)
                    {
                        Some((m.start(), m.end()))
                    } else {
                        None
                    }
                })
                .next()
        }) {
            cursor.index = start;
            editor.set_cursor(cursor);

            // Highlight the searched text.
            editor.set_selection(Selection::Normal(Cursor::new(cursor.line, end)));
            return;
        }

        cursor.line += 1;

        // Wrap once: on reaching the last line, restart from line 0.
        if !wrapped && cursor.line == editor.with_buffer(|buffer| buffer.lines.len()) {
            cursor.line = 0;
            wrapped = true;
        }
    }

    // No match: clear any previous highlight.
    editor.set_selection(Selection::None);
}

/// Clear the viewer's match highlight — the selection set by
/// [`search_next`]. Called when the search query becomes empty, since
/// `search_next` itself ignores empty queries.
pub fn clear_highlight(editor: &Mutex<SyntaxEditor<'static, 'static>>) {
    let mut editor = editor.lock().unwrap();
    editor.set_selection(Selection::None);
}

/// The headers pane: a list of `key: value` rows plus a copy button.
fn header_pane(state: &MessagesTabState) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();
    let mut column = widget::column::with_capacity(8).spacing(spacing.space_xs);

    match state.viewer.as_ref() {
        Some(row) if !row.message.headers.is_empty() => {
            for header in &row.message.headers {
                column = column.push(widget::text(format!(
                    "{}: {}",
                    header.key,
                    header.value.as_deref().unwrap_or("")
                )));
            }
            column = column.push(widget::space().height(spacing.space_s)).push(
                widget::button::standard(fl!("copy-headers"))
                    .on_press(Message::MessagesViewerCopyHeaders),
            );
        }
        Some(_) => {
            column = column.push(widget::text::caption(fl!("no-headers")));
        }
        None => {
            column = column.push(widget::text::caption(fl!("no-message-selected")));
        }
    }

    column.into()
}
