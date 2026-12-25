// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Topics page: a tab bar with one tab per connected connection, a topics
//! table, and a contextual toolbar. Port of krust's topics page onto
//! libcosmic's real `table` widget.

use std::borrow::Cow;
use std::cmp::Ordering;

use cosmic::iced::{
    Alignment, Length,
    widget::scrollable::{Direction, Scrollbar},
};
use cosmic::widget::{self, icon, table};
use cosmic::{Apply, Element};

use crate::app::{MenuAction, Message};
use crate::backend::repository::{KrustTopic, KrustTopicCache};
use crate::fl;

/// Total fixed width of the topics table: the sum of the four column
/// widths. The table scrolls horizontally, so narrow windows never
/// squeeze columns into each other.
const TOPICS_TABLE_WIDTH: f32 = 800.0;

/// Column categories of the topics table.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TopicCategory {
    /// Favourite star (not sortable).
    Favourite,
    /// Topic name (sortable).
    #[default]
    Name,
    /// Partition count (sortable).
    Partitions,
    /// Cache mode (not sortable).
    Cache,
}

impl std::fmt::Display for TopicCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Favourite => f.write_str(&fl!("favourite")),
            Self::Name => f.write_str(&fl!("name")),
            Self::Partitions => f.write_str(&fl!("partitions")),
            Self::Cache => f.write_str(&fl!("cache")),
        }
    }
}

impl table::ItemCategory for TopicCategory {
    fn width(&self) -> Length {
        // Fixed widths, each wide enough for its header text plus the sort
        // arrow: libcosmic table cells do not clip, so a column narrower
        // than its header would bleed into the next one.
        match self {
            Self::Favourite => Length::Fixed(110.0),
            Self::Name => Length::Fixed(400.0),
            Self::Partitions => Length::Fixed(140.0),
            Self::Cache => Length::Fixed(150.0),
        }
    }
}

/// One row of the topics table.
#[derive(Debug, Clone)]
pub struct TopicRow {
    /// Topic name.
    pub name: String,
    /// Number of partitions.
    pub partitions: usize,
    /// Whether the topic is marked as a favourite.
    pub favourite: bool,
    /// Cache settings, if the topic is cached.
    pub cache: Option<KrustTopicCache>,
}

impl From<&KrustTopic> for TopicRow {
    fn from(topic: &KrustTopic) -> Self {
        Self {
            name: topic.name.clone(),
            partitions: topic.partitions.len(),
            favourite: topic.favourite.unwrap_or(false),
            cache: topic.cached.clone(),
        }
    }
}

impl table::ItemInterface<TopicCategory> for TopicRow {
    fn get_icon(&self, category: TopicCategory) -> Option<cosmic::widget::Icon> {
        if category == TopicCategory::Favourite {
            let name = if self.favourite {
                "starred-symbolic"
            } else {
                "star-symbolic"
            };
            Some(icon::from_name(name).icon())
        } else {
            None
        }
    }

    fn get_text(&self, category: TopicCategory) -> Cow<'static, str> {
        match category {
            TopicCategory::Name => {
                // libcosmic table cells cannot ellipsize, so overlong names
                // are truncated to stay inside the fixed column width.
                const MAX_NAME_CHARS: usize = 50;
                if self.name.chars().count() <= MAX_NAME_CHARS {
                    Cow::Owned(self.name.clone())
                } else {
                    let truncated: String = self.name.chars().take(MAX_NAME_CHARS).collect();
                    Cow::Owned(format!("{truncated}…"))
                }
            }
            TopicCategory::Partitions => Cow::Owned(self.partitions.to_string()),
            TopicCategory::Cache => Cow::Owned(
                self.cache
                    .as_ref()
                    .map(|cache| cache.fetch_mode.to_string())
                    .unwrap_or_default(),
            ),
            // The favourite column is represented by the star icon only.
            TopicCategory::Favourite => Cow::Borrowed(""),
        }
    }

    fn compare(&self, other: &Self, category: TopicCategory) -> Ordering {
        match category {
            // Favourites first.
            TopicCategory::Favourite => other.favourite.cmp(&self.favourite),
            // Favourites first, then case-insensitive name.
            TopicCategory::Name => other
                .favourite
                .cmp(&self.favourite)
                .then_with(|| self.name.to_lowercase().cmp(&other.name.to_lowercase())),
            TopicCategory::Partitions => self.partitions.cmp(&other.partitions),
            // The cache column is not sortable.
            TopicCategory::Cache => Ordering::Equal,
        }
    }
}

/// State of a single connection's topics tab.
pub struct TopicsTabState {
    /// Current search query (case-insensitive substring of the name).
    pub search: String,
    /// Whether to show only favourites.
    pub favourites_only: bool,
    /// Canonical row order (unfiltered), as listed from the broker.
    pub rows: Vec<TopicRow>,
    /// The table model rendered for this tab.
    pub table: table::SingleSelectModel<TopicRow, TopicCategory>,
    /// Current sort, if the user clicked a sortable category header.
    pub sort: Option<(TopicCategory, bool)>,
}

impl TopicsTabState {
    /// A fresh, empty tab state.
    pub fn new() -> Self {
        Self {
            search: String::new(),
            favourites_only: false,
            rows: Vec::new(),
            table: table::SingleSelectModel::new(vec![
                TopicCategory::Favourite,
                TopicCategory::Name,
                TopicCategory::Partitions,
                TopicCategory::Cache,
            ]),
            sort: None,
        }
    }

    /// Rebuild the table model from [`Self::rows`], applying the current
    /// filters and sort.
    pub fn rebuild(&mut self) {
        self.table.clear();
        for row in self.filtered() {
            let _ = self.table.insert(row);
        }
        if let Some((category, ascending)) = self.sort {
            self.table.sort(category, ascending);
        }
    }

    /// Rows matching the search query and favourites filter.
    fn filtered(&self) -> Vec<TopicRow> {
        let query = self.search.to_lowercase();
        self.rows
            .iter()
            .filter(|row| {
                (!self.favourites_only || row.favourite)
                    && (query.is_empty() || row.name.to_lowercase().contains(&query))
            })
            .cloned()
            .collect()
    }

    /// Name of the currently selected topic, if any.
    pub fn selected(&self) -> Option<&str> {
        self.table
            .item(self.table.active())
            .map(|row| row.name.as_str())
    }
}

/// Build the topics page content for a single tab: toolbar + table.
pub fn view(state: &TopicsTabState) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();

    // Selection drives the contextual toolbar buttons.
    let selected = state.table.item(state.table.active());
    let has_selection = selected.is_some();
    let favourite_selected = selected.map(|row| row.favourite).unwrap_or(false);

    let search = widget::text_input(fl!("search-topics"), &state.search)
        .on_input(Message::TopicsSearch)
        .width(Length::Fixed(280.0));

    let favourites_filter = widget::row::with_capacity(2)
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(
            widget::toggler(state.favourites_only).on_toggle(Message::TopicsToggleFavouritesFilter),
        )
        .push(widget::text(fl!("favourites")));

    let favourite_button = widget::tooltip(
        widget::button::icon(
            icon::from_name(if favourite_selected {
                "starred-symbolic"
            } else {
                "star-symbolic"
            })
            .size(16),
        )
        .on_press_maybe(if has_selection {
            Some(Message::TopicsToggleFavourite)
        } else {
            None
        }),
        widget::text(fl!("toggle-favourite")),
        widget::tooltip::Position::Top,
    );

    let create_button = widget::tooltip(
        widget::button::suggested(fl!("create-topic")).on_press(Message::TopicsCreateTopic),
        widget::text(fl!("create-topic")),
        widget::tooltip::Position::Top,
    );

    let delete_button = widget::tooltip(
        widget::button::icon(icon::from_name("edit-delete-symbolic").size(16)).on_press_maybe(
            if has_selection {
                Some(Message::TopicsDeleteTopic)
            } else {
                None
            },
        ),
        widget::text(fl!("delete")),
        widget::tooltip::Position::Top,
    );

    let refresh_button = widget::tooltip(
        widget::button::icon(icon::from_name("media-playlist-repeat-symbolic").size(16))
            .on_press(Message::TopicsRefresh),
        widget::text(fl!("refresh")),
        widget::tooltip::Position::Top,
    );

    // A wrapping flex row: on narrow windows the controls flow onto
    // additional lines instead of overflowing out of reach. The Fill space
    // keeps the action buttons right-aligned while there is room.
    let toolbar = widget::flex_row(vec![
        search.into(),
        favourites_filter.into(),
        widget::space().width(Length::Fill).into(),
        favourite_button.into(),
        create_button.into(),
        delete_button.into(),
        refresh_button.into(),
    ])
    .spacing(spacing.space_s)
    .justify_items(Alignment::Center)
    .width(Length::Fill);

    let table_widget = widget::table(&state.table)
        .on_item_left_click(Message::TopicsItemSelect)
        .on_item_double_click(Message::TopicsOpenTopic)
        .on_category_left_click(Message::TopicsCategorySelect)
        .on_item_right_click(Message::TopicsItemRightClick)
        .item_context(|_row: &TopicRow| {
            Some(widget::menu::items(
                &std::collections::HashMap::new(),
                vec![
                    widget::menu::Item::Button(
                        fl!("copy-topic-name"),
                        None,
                        MenuAction::CopyTopicName,
                    ),
                    widget::menu::Item::Button(
                        fl!("toggle-favourite"),
                        None,
                        MenuAction::ToggleTopicFavourite,
                    ),
                ],
            ))
        })
        .width(Length::Fixed(TOPICS_TABLE_WIDTH))
        .apply(Element::from);

    // Horizontal scrolling keeps the fixed-width columns from overlapping
    // when the window is narrower than the table; vertical scrolling keeps
    // long topic lists usable.
    let table_scroll = widget::scrollable(table_widget)
        .direction(Direction::Both {
            vertical: Scrollbar::new(),
            horizontal: Scrollbar::new(),
        })
        .width(Length::Fill)
        .height(Length::Fill);

    widget::column::with_capacity(2)
        .spacing(spacing.space_s)
        .push(toolbar)
        .push(table_scroll)
        .padding(spacing.space_s)
        .height(Length::Fill)
        .into()
}
