// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Messages page: a tab bar with one tab per open topic, a messages table, a
//! message viewer, and a contextual toolbar + pagination. Port of krust's
//! messages page onto libcosmic's real `table` widget.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::sync::Mutex;

use cosmic::Element;
use cosmic::iced::{
    Alignment, Border, Length,
    core::text::{Ellipsize, EllipsizeHeightLimit, Shaping},
    widget::{
        List,
        list::Content,
        scrollable::{Direction, Scrollbar},
    },
};
use cosmic::widget::{self, icon, segmented_button};
use cosmic_text::SyntaxEditor;
use tokio_util::sync::CancellationToken;

use crate::app::Message;
use crate::backend::kafka::KafkaFetch;
use crate::backend::repository::{
    KrustConnection, KrustMessage, KrustTopic, KrustTopicCache, SearchScope,
};
use crate::backend::worker::MessagesMode;
use crate::fl;
use crate::ui::message_viewer::{self, ViewerMode};
use crate::ui::text_box;

/// Page sizes available for cached topics. The cache settings store the
/// *index* of the current page size, not the size itself.
pub const AVAILABLE_PAGE_SIZES: [u16; 7] = [1000, 2000, 5000, 7000, 10000, 20000, 50000];

/// Default maximum messages per partition in live mode.
pub const DEFAULT_MAX_MESSAGES: f64 = 1000.0;

/// Key identifying a messages tab (a topic of a connection).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessagesTabKey {
    /// Connection the topic belongs to.
    pub connection_id: isize,
    /// Topic name.
    pub topic_name: String,
}

/// Column categories of the messages table.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MessageCategory {
    /// Message partition (sortable).
    Partition,
    /// Message offset (sortable).
    #[default]
    Offset,
    /// Message key (not sortable).
    Key,
    /// Message value (not sortable).
    Value,
    /// Message timestamp (sortable).
    Timestamp,
}

impl std::fmt::Display for MessageCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Partition => f.write_str(&fl!("partition")),
            Self::Offset => f.write_str(&fl!("offset")),
            Self::Key => f.write_str(&fl!("key")),
            Self::Value => f.write_str(&fl!("value")),
            Self::Timestamp => f.write_str(&fl!("timestamp")),
        }
    }
}

impl MessageCategory {
    /// The fixed column width of this category. The table is not fluid:
    /// rows live in a virtualized list, so every column has a fixed size.
    pub fn width(&self) -> Length {
        match self {
            Self::Partition => Length::Fixed(90.0),
            Self::Offset => Length::Fixed(90.0),
            Self::Key => Length::Fixed(280.0),
            Self::Value => Length::Fixed(480.0),
            Self::Timestamp => Length::Fixed(210.0),
        }
    }
}

/// The table columns, in display order.
const MESSAGE_CATEGORIES: [MessageCategory; 5] = [
    MessageCategory::Partition,
    MessageCategory::Offset,
    MessageCategory::Key,
    MessageCategory::Value,
    MessageCategory::Timestamp,
];

/// Total width of the five fixed columns; keep in sync with
/// [`MessageCategory::width`].
const MESSAGES_TABLE_WIDTH: f32 = 1150.0;

/// Map a category to its SQL column name (cached-mode server sorting).
pub fn cache_order_column(category: MessageCategory) -> &'static str {
    match category {
        MessageCategory::Partition => "partition",
        MessageCategory::Offset => "offset",
        MessageCategory::Timestamp => "timestamp",
        MessageCategory::Key => "key",
        MessageCategory::Value => "value",
    }
}

/// Format an epoch-millis timestamp in the hardcoded `America/Sao_Paulo`
/// timezone using `formatter` (a chrono format string).
pub fn format_timestamp(ms: i64, formatter: &str) -> String {
    use chrono::{TimeZone, Utc};
    use chrono_tz::America;
    Utc.timestamp_millis_opt(ms)
        .single()
        .map(|dt| {
            dt.with_timezone(&America::Sao_Paulo)
                .format(formatter)
                .to_string()
        })
        .unwrap_or_default()
}

/// Collapse line breaks (LF, CRLF and CR) to single spaces.
fn collapse_line_breaks(value: &str) -> String {
    value.replace("\r\n", "\n").replace(['\r', '\n'], " ")
}

/// Collapse line breaks to spaces and truncate to 40 characters (krust semantics).
fn display_key(value: &str) -> String {
    let collapsed = collapse_line_breaks(value);
    if collapsed.chars().count() >= 40 {
        format!("{}...", collapsed.chars().take(40).collect::<String>())
    } else {
        collapsed
    }
}

/// Collapse line breaks to spaces for table display.
fn display_value(value: &str) -> String {
    collapse_line_breaks(value)
}

/// The format used when copying the selected messages to the clipboard.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum CopyFormat {
    /// All selected rows as CSV (delimiter `;`, with a header row).
    #[default]
    AllAsCsv,
    /// `key,value` pairs, one per line.
    KeyValue,
    /// Values only, one per line.
    Value,
    /// Keys only, one per line.
    Key,
}

/// Re-serialize a value compactly when it is valid JSON, otherwise strip
/// newlines (krust copy semantics).
fn clean_value(value: &str) -> String {
    match serde_json::from_str::<serde_json::Value>(value) {
        Ok(json) => json.to_string(),
        Err(_) => value.replace('\n', ""),
    }
}

/// Copy the selected rows as CSV: delimiter `;`, header
/// `PARTITION;OFFSET;KEY;VALUE;TIMESTAMP`.
pub fn copy_all_as_csv(rows: &[KrustMessage], timestamp_formatter: &str) -> String {
    let mut wtr = csv::WriterBuilder::new()
        .delimiter(b';')
        .quote_style(csv::QuoteStyle::NonNumeric)
        .from_writer(vec![]);
    let _ = wtr.write_record(["PARTITION", "OFFSET", "KEY", "VALUE", "TIMESTAMP"]);
    for message in rows {
        let partition = message.partition.map(|p| p.to_string()).unwrap_or_default();
        let timestamp =
            format_timestamp(message.timestamp.unwrap_or_default(), timestamp_formatter);
        let record = [
            partition,
            message.offset.to_string(),
            message.key.clone().unwrap_or_default(),
            clean_value(&message.value),
            timestamp,
        ];
        let _ = wtr.write_record(record);
    }
    String::from_utf8(wtr.into_inner().unwrap_or_default()).unwrap_or_default()
}

/// Copy `key,value` pairs, one per line.
pub fn copy_key_value(rows: &[KrustMessage]) -> String {
    rows.iter()
        .map(|message| {
            format!(
                "{},{}\n",
                message.key.clone().unwrap_or_default(),
                clean_value(&message.value)
            )
        })
        .collect()
}

/// Copy the values only, one per line.
pub fn copy_value(rows: &[KrustMessage]) -> String {
    rows.iter()
        .map(|message| format!("{}\n", clean_value(&message.value)))
        .collect()
}

/// Copy the keys only, one per line.
pub fn copy_key(rows: &[KrustMessage]) -> String {
    rows.iter()
        .map(|message| format!("{}\n", message.key.clone().unwrap_or_default()))
        .collect()
}

/// One row of the messages table.
#[derive(Debug, Clone)]
pub struct MessageRow {
    /// The underlying Kafka message.
    pub message: KrustMessage,
    /// Pre-formatted timestamp text (America/Sao_Paulo).
    pub timestamp_text: String,
}

impl MessageRow {
    /// Build a row, formatting the message timestamp with `formatter`.
    pub fn new(message: KrustMessage, formatter: &str) -> Self {
        Self {
            timestamp_text: message
                .timestamp
                .map(|ts| format_timestamp(ts, formatter))
                .unwrap_or_default(),
            message,
        }
    }

    /// The cell text for a category (table rendering).
    pub fn text(&self, category: MessageCategory) -> Cow<'static, str> {
        match category {
            MessageCategory::Partition => {
                Cow::Owned(self.message.partition.unwrap_or_default().to_string())
            }
            MessageCategory::Offset => Cow::Owned(self.message.offset.to_string()),
            MessageCategory::Key => Cow::Owned(
                self.message
                    .key
                    .as_deref()
                    .map(display_key)
                    .unwrap_or_default(),
            ),
            MessageCategory::Value => Cow::Owned(display_value(&self.message.value)),
            MessageCategory::Timestamp => Cow::Owned(self.timestamp_text.clone()),
        }
    }

    /// Compare two rows by a category (live-mode client-side sort).
    pub fn compare(&self, other: &Self, category: MessageCategory) -> Ordering {
        match category {
            MessageCategory::Partition => self
                .message
                .partition
                .unwrap_or_default()
                .cmp(&other.message.partition.unwrap_or_default()),
            MessageCategory::Offset => self.message.offset.cmp(&other.message.offset),
            MessageCategory::Timestamp => self
                .message
                .timestamp
                .unwrap_or_default()
                .cmp(&other.message.timestamp.unwrap_or_default()),
            // Key and Value are not sortable.
            MessageCategory::Key | MessageCategory::Value => Ordering::Equal,
        }
    }
}

/// State of a single topic's messages tab.
pub struct MessagesTabState {
    /// Connection the topic belongs to.
    #[allow(dead_code)]
    pub connection_id: isize,
    /// Topic name.
    pub topic_name: String,
    /// The connection (for building fetch requests).
    pub connection: KrustConnection,
    /// The topic (for building fetch requests and cache info).
    pub topic: KrustTopic,
    /// Live or cached mode.
    pub mode: MessagesMode,
    /// Canonical rows (live: all fetched; cached: the current server page).
    pub rows: Vec<MessageRow>,
    /// Virtualized list content: the visible, filtered and sorted rows.
    pub list_content: Content<MessageRow>,
    /// Selected row indices into `list_content` (plain click replaces,
    /// ctrl-click toggles, shift-click extends from [`Self::select_anchor`]).
    pub selected: Vec<usize>,
    /// Anchor row for shift-click range selection: the last row clicked
    /// without shift, or `None` when no anchor exists.
    pub select_anchor: Option<usize>,
    /// Scrollable ids keeping the fixed header aligned with the body.
    pub scroll_table_id: widget::Id,
    pub scroll_header_id: widget::Id,
    /// Current client-side sort (live mode), if a header was clicked.
    pub sort: Option<(MessageCategory, bool)>,
    /// Current search query.
    pub search: String,
    /// Search scope.
    pub search_scope: SearchScope,
    /// Newest or oldest fetch direction.
    pub fetch_type: KafkaFetch,
    /// Maximum messages per partition (live mode).
    pub max_messages: f64,
    /// Current page (cached mode), 1-based.
    pub page: usize,
    /// Raw text of the page input field.
    pub page_input: String,
    /// Messages per page (cached mode).
    pub page_size: u16,
    /// Total messages (from the last fetch or the counter).
    pub total: isize,
    /// Total counter result (live mode), refreshed on demand.
    pub total_counter: Option<isize>,
    /// Cancellation token for the in-flight fetch.
    pub token: CancellationToken,
    /// True while a fetch (which may be building the topic cache) is in
    /// flight. The topic cache DB allows a single connection at a time
    /// (locking_mode=EXCLUSIVE); this guards against opening a second one.
    pub fetching: bool,
    /// Cache settings, if the topic is cached.
    pub cache_settings: Option<KrustTopicCache>,
    /// Timestamp format string from the settings.
    pub timestamp_formatter: String,
    /// The message shown in the viewer, if any.
    pub viewer: Option<MessageRow>,
    /// Viewer segmented control (Value / Header).
    pub viewer_tabs: segmented_button::SingleSelectModel,
    /// The viewer's syntax-highlighted value editor.
    pub viewer_editor: Mutex<SyntaxEditor<'static, 'static>>,
    /// The viewer's search query (Value mode).
    pub viewer_search: String,
}

impl MessagesTabState {
    /// Build a fresh tab state for a topic of a connection.
    pub fn new(connection: KrustConnection, topic: KrustTopic, formatter: &str) -> Self {
        let connection_id = topic.connection_id.unwrap_or_default();
        let topic_name = topic.name.clone();
        // Cached topics open in cached mode; others live.
        let mode = if topic.cached.is_some() {
            MessagesMode::Cached { refresh: false }
        } else {
            MessagesMode::Live
        };
        // The cache settings store the page-size *index*.
        let page_size = topic
            .cached
            .as_ref()
            .and_then(|cache| {
                AVAILABLE_PAGE_SIZES
                    .get(cache.default_page_size as usize)
                    .copied()
            })
            .unwrap_or(AVAILABLE_PAGE_SIZES[0]);

        let cache_settings = topic.cached.clone();

        let mut viewer_tabs = segmented_button::SingleSelectModel::default();
        viewer_tabs
            .insert()
            .text(fl!("value"))
            .data(ViewerMode::Value)
            .activate();
        viewer_tabs
            .insert()
            .text(fl!("headers"))
            .data(ViewerMode::Header);

        Self {
            connection_id,
            topic_name,
            connection,
            topic,
            mode,
            rows: Vec::new(),
            list_content: Content::new(),
            selected: Vec::new(),
            select_anchor: None,
            scroll_table_id: widget::Id::unique(),
            scroll_header_id: widget::Id::unique(),
            sort: None,
            search: String::new(),
            search_scope: SearchScope::default(),
            fetch_type: KafkaFetch::default(),
            max_messages: DEFAULT_MAX_MESSAGES,
            page: 1,
            page_input: String::new(),
            page_size,
            total: 0,
            total_counter: None,
            token: CancellationToken::new(),
            fetching: false,
            cache_settings,
            timestamp_formatter: formatter.to_string(),
            viewer: None,
            viewer_tabs,
            viewer_editor: Mutex::new(text_box::new_viewer_editor()),
            viewer_search: String::new(),
        }
    }

    /// Rebuild the list content from [`Self::rows`], applying the live-mode
    /// search filter and sort.
    pub fn rebuild(&mut self) {
        // Row indices are invalid once the content changes.
        self.selected.clear();
        self.select_anchor = None;
        self.refresh_content();
    }

    /// Empty the table: drop the rows, the selection, the viewer and the
    /// total, then rebuild the (now empty) list content. Used right before
    /// a fetch or a cache rebuild replaces the content, so stale messages
    /// are not shown while the new ones are in flight.
    pub fn clear_table(&mut self) {
        self.rows.clear();
        self.total = 0;
        self.viewer = None;
        self.rebuild();
    }

    /// Re-derive the list content (search filter + sort) from [`Self::rows`],
    /// keeping the current selection.
    ///
    /// The iced `List` widget has no id, so the runtime matches list widgets
    /// by type alone: the list's tree state (layout offsets, visible layouts,
    /// computing task) survives a messages-tab switch or a page remount.
    /// Building fresh [`Content`] marks it new, which forces the list to
    /// recompute its layout from scratch. Without that, state left over from
    /// the previously visible tab indexes into the new row set — panicking
    /// inside `List::layout`/`List::update` whenever the new tab has fewer
    /// rows than the old one.
    pub fn refresh_content(&mut self) {
        let mut rows = self.visible_rows();
        // Only live mode sorts client-side; cached pages arrive server-sorted.
        if matches!(self.mode, MessagesMode::Live)
            && let Some((category, ascending)) = self.sort
        {
            rows.sort_by(|a, b| {
                let ordering = MessageRow::compare(a, b, category);
                if ascending {
                    ordering
                } else {
                    ordering.reverse()
                }
            });
        }
        self.list_content = Content::with_items(rows);
    }

    /// Rows visible in the table (the live search filter applied).
    fn visible_rows(&self) -> Vec<MessageRow> {
        if matches!(self.mode, MessagesMode::Live) && !self.search.is_empty() {
            self.rows
                .iter()
                .filter(|row| self.matches_search(row))
                .cloned()
                .collect()
        } else {
            self.rows.clone()
        }
    }

    /// Whether a row matches the search query within the current scope.
    fn matches_search(&self, row: &MessageRow) -> bool {
        let term = self.search.as_str();
        let headers_match = || {
            row.message.headers.iter().any(|header| {
                header.key.contains(term) || header.value.as_deref().unwrap_or("").contains(term)
            })
        };
        match self.search_scope {
            SearchScope::Value => row.message.value.contains(term),
            SearchScope::Headers => headers_match(),
            SearchScope::ValueHeaders => row.message.value.contains(term) || headers_match(),
        }
    }

    /// The currently selected rows (for the viewer and selection actions),
    /// in table order.
    pub fn selected_rows(&self) -> Vec<MessageRow> {
        let mut selected = self.selected.clone();
        selected.sort_unstable();
        selected
            .iter()
            .filter_map(|&index| self.list_content.get(index).cloned())
            .collect()
    }
}

/// An icon button with a tooltip, optionally disabled via `None`.
fn icon_button(
    name: &'static str,
    tooltip: String,
    on_press: Option<Message>,
) -> Element<'static, Message> {
    widget::tooltip(
        widget::button::icon(icon::from_name(name).size(16)).on_press_maybe(on_press),
        widget::text(tooltip),
        widget::tooltip::Position::Top,
    )
    .into()
}

/// Build the contextual toolbar for a messages tab.
fn toolbar(state: &MessagesTabState, cached: bool) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();

    let fetch = icon_button(
        "media-playback-start-symbolic",
        fl!("show-messages"),
        // Disabled while a fetch/cache build is in flight: a second
        // connection to the topic cache DB would hit "database is locked".
        if state.fetching {
            None
        } else {
            Some(Message::MessagesFetch)
        },
    );
    let stop = icon_button(
        "media-playback-stop-symbolic",
        fl!("stop"),
        Some(Message::MessagesStop),
    );
    let refresh_cache = icon_button(
        "media-playlist-repeat-symbolic",
        fl!("refresh-cache"),
        Some(Message::MessagesRefreshCache),
    );
    let send = icon_button(
        "list-add-symbolic",
        fl!("send-messages"),
        Some(Message::MessagesOpenSendDialog),
    );
    let cache_settings = icon_button(
        "emblem-system-symbolic",
        fl!("cache-settings"),
        Some(Message::MessagesOpenCacheSettings),
    );

    let cache_toggler = widget::row::with_capacity(2)
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(widget::toggler(cached).on_toggle(Message::MessagesToggleMode))
        .push(widget::text(fl!("cache")));

    let cache_timestamp: Option<Element<'_, Message>> = state
        .cache_settings
        .as_ref()
        .and_then(|cache| cache.last_updated)
        .map(|ts| widget::text::caption(format_timestamp(ts, &state.timestamp_formatter)).into());

    let destroy_cache = icon_button(
        "edit-delete-symbolic",
        fl!("destroy-cache"),
        Some(Message::MessagesDestroyCache),
    );

    // Selection-driven copy/resend actions (krust's row context menu, rebuilt
    // as toolbar buttons per user direction). Enabled only with a selection.
    let has_selection = !state.selected.is_empty();
    let copy_csv = icon_button(
        "edit-copy-symbolic",
        fl!("copy-csv"),
        has_selection.then_some(Message::MessagesCopy(CopyFormat::AllAsCsv)),
    );
    let copy_key_value = icon_button(
        "edit-copy-symbolic",
        fl!("copy-key-value"),
        has_selection.then_some(Message::MessagesCopy(CopyFormat::KeyValue)),
    );
    let copy_value = icon_button(
        "edit-copy-symbolic",
        fl!("copy-value"),
        has_selection.then_some(Message::MessagesCopy(CopyFormat::Value)),
    );
    let copy_key = icon_button(
        "edit-copy-symbolic",
        fl!("copy-key"),
        has_selection.then_some(Message::MessagesCopy(CopyFormat::Key)),
    );
    let resend_key_value = icon_button(
        "mail-send-symbolic",
        fl!("resend-key-value"),
        has_selection.then_some(Message::MessagesResend { with_key: true }),
    );
    let resend_value = icon_button(
        "mail-send-symbolic",
        fl!("resend-value"),
        has_selection.then_some(Message::MessagesResend { with_key: false }),
    );

    let search = widget::text_input::search_input(fl!("search-messages"), &state.search)
        .on_input(Message::MessagesSearch)
        .on_submit(|_| Message::MessagesSearchSubmit)
        .on_clear(Message::MessagesSearchClear)
        .width(Length::Fixed(240.0));

    let scope_labels: Vec<String> = vec![fl!("value"), fl!("headers"), fl!("value-headers")];
    let scope_index = SearchScope::VALUES
        .iter()
        .position(|scope| scope == &state.search_scope)
        .unwrap_or(0);
    let scope = widget::tooltip(
        widget::dropdown(
            scope_labels,
            Some(scope_index),
            Message::MessagesSearchScopeSet,
        ),
        widget::text(fl!("scope")),
        widget::tooltip::Position::Top,
    );

    let fetch_labels: Vec<String> = vec![fl!("newest"), fl!("oldest")];
    let fetch_index = KafkaFetch::VALUES
        .iter()
        .position(|fetch| fetch == &state.fetch_type)
        .unwrap_or(0);
    let fetch_type = widget::tooltip(
        widget::dropdown(
            fetch_labels,
            Some(fetch_index),
            Message::MessagesFetchTypeSet,
        ),
        widget::text(fl!("fetch-type")),
        widget::tooltip::Position::Top,
    );

    // A wrapping flex row (same treatment as the topics toolbar): the many
    // fetch/copy/resend controls flow onto additional lines on narrow
    // windows instead of overflowing out of reach. The Fill space keeps the
    // search group right-aligned while there is room.
    let mut children: Vec<Element<'_, Message>> = vec![fetch, stop];
    if cached {
        children.push(refresh_cache);
    }
    children.push(send);
    children.push(cache_settings);
    children.push(cache_toggler.into());
    if let Some(timestamp) = cache_timestamp {
        children.push(timestamp);
    }
    if cached {
        children.push(destroy_cache);
    }
    children.push(copy_csv);
    children.push(copy_key_value);
    children.push(copy_value);
    children.push(copy_key);
    children.push(resend_key_value);
    children.push(resend_value);
    children.push(widget::space().width(Length::Fill).into());
    children.push(search.into());
    children.push(scope.into());
    children.push(fetch_type.into());

    widget::flex_row(children)
        .spacing(spacing.space_s)
        .justify_items(Alignment::Center)
        .width(Length::Fill)
        .into()
}

/// Build the pagination row (live: total counter + max messages; cached: page
/// navigation + page size).
fn pagination(state: &MessagesTabState, cached: bool) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();

    if cached {
        let last_page = last_page(state).max(1);
        let total = widget::text(format!("{}: {}", fl!("total"), state.total));
        let previous = icon_button(
            "go-previous-symbolic",
            fl!("previous"),
            Some(Message::MessagesPrevPage),
        );
        let page_input = widget::text_input(fl!("page"), &state.page_input)
            .on_input(Message::MessagesPageInput)
            .on_submit(|_| Message::MessagesGotoPage)
            .width(Length::Fixed(70.0));
        let of_total = widget::text(format!("{} {}", fl!("of"), last_page));
        let next = icon_button(
            "go-next-symbolic",
            fl!("next"),
            Some(Message::MessagesNextPage),
        );

        let page_size_labels: Vec<String> = AVAILABLE_PAGE_SIZES
            .iter()
            .map(|size| size.to_string())
            .collect();
        let page_size_index = AVAILABLE_PAGE_SIZES
            .iter()
            .position(|size| *size == state.page_size)
            .unwrap_or(0);
        let page_size = widget::row::with_capacity(2)
            .spacing(spacing.space_xs)
            .align_y(Alignment::Center)
            .push(widget::text(fl!("page-size")))
            .push(widget::dropdown(
                page_size_labels,
                Some(page_size_index),
                Message::MessagesPageSizeSet,
            ));

        // A wrapping flex row (same treatment as the toolbars): on narrow
        // windows the page controls flow onto additional lines instead of
        // clipping the page-size dropdown. The Fill space keeps the paging
        // controls right-aligned while there is room.
        widget::flex_row(vec![
            total.into(),
            widget::space().width(Length::Fill).into(),
            previous,
            page_input.into(),
            of_total.into(),
            next,
            page_size.into(),
        ])
        .spacing(spacing.space_s)
        .justify_items(Alignment::Center)
        .width(Length::Fill)
        .into()
    } else {
        // Live mode shows the original krust's two counters side by side:
        //   "Messages: <n>" — the rows currently in the table; a live search
        //       refilters this count (LiveSearchMessages refills it from the
        //       filtered model), so it tracks the search box.
        //   "Total: <n>"    — the broker-wide total, refreshed on demand via
        //       the adjacent button; an em dash until the first refresh.
        let messages_count = if state.search.is_empty() {
            state.total
        } else {
            state.list_content.len() as isize
        };
        let messages = widget::text(format!("{}: {}", fl!("messages"), messages_count));
        let total = match state.total_counter {
            Some(count) => widget::text(format!("{}: {}", fl!("total"), count)),
            None => widget::text(format!("{}: —", fl!("total"))),
        };
        let refresh_total = icon_button(
            "media-playlist-repeat-symbolic",
            fl!("refresh"),
            Some(Message::MessagesRefreshTotalCounter),
        );
        let max_messages = widget::spin_button(
            state.max_messages.to_string(),
            fl!("max-messages"),
            state.max_messages,
            1000.0,
            1.0,
            500000.0,
            Message::MessagesMaxMessages,
        );

        widget::row::with_capacity(5)
            .spacing(spacing.space_s)
            .align_y(Alignment::Center)
            .push(messages)
            .push(total)
            .push(refresh_total)
            .push(widget::space().width(Length::Fill))
            .push(max_messages)
            .into()
    }
}

/// The last page number given the total and page size.
pub fn last_page(state: &MessagesTabState) -> isize {
    if state.page_size == 0 {
        return 1;
    }
    (state.total as f64 / state.page_size as f64).ceil() as isize
}

/// Build the fixed table header: one clickable, sortable column per
/// category. Lives in its own horizontal scrollable, kept aligned with the
/// body by scroll messages.
fn table_header(state: &MessagesTabState) -> Element<'static, Message> {
    let mut header =
        widget::row::with_capacity(MESSAGE_CATEGORIES.len()).align_y(Alignment::Center);
    for &category in &MESSAGE_CATEGORIES {
        let mut label = widget::row::with_capacity(2).align_y(Alignment::Center);
        label = label.push(widget::text::heading(category.to_string()));
        if let Some((_, ascending)) = state.sort.filter(|(sorted, _)| *sorted == category) {
            label = label.push(
                widget::icon::from_name(if ascending {
                    "pan-up-symbolic"
                } else {
                    "pan-down-symbolic"
                })
                .size(16),
            );
        }
        let container = widget::container(label)
            .align_x(Alignment::Start)
            .align_y(Alignment::Center)
            .padding([0, 8])
            .height(Length::Fixed(40.0))
            .width(category.width());
        header = header.push(
            widget::mouse_area(container).on_press(Message::MessagesCategorySelect(category)),
        );
    }
    header.into()
}

/// Build one table row: a divider plus one fixed-width, ellipsized cell per
/// category. Selected rows get the accent highlight.
fn message_row<'a>(
    state: &'a MessagesTabState,
    index: usize,
    row: &'a MessageRow,
) -> Element<'a, Message> {
    let mut cells = widget::row::with_capacity(MESSAGE_CATEGORIES.len()).align_y(Alignment::Center);
    for &category in &MESSAGE_CATEGORIES {
        cells = cells.push(
            widget::container(
                widget::text(row.text(category))
                    .ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1)))
                    .shaping(Shaping::Basic),
            )
            .align_x(Alignment::Start)
            .align_y(Alignment::Center)
            .padding([0, 8])
            .height(Length::Fixed(40.0))
            .width(category.width()),
        );
    }
    let mut container = widget::container(cells);
    if state.selected.contains(&index) {
        container = container.style(|theme| {
            let cosmic = theme.cosmic();
            widget::container::Style {
                text_color: Some(cosmic.on_accent_color().into()),
                background: Some(cosmic.accent_color().into()),
                border: Border {
                    radius: cosmic.corner_radii.radius_xs.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        });
    }
    widget::column::with_capacity(2)
        .push(widget::divider::horizontal::default())
        .push(widget::mouse_area(container).on_press(Message::MessagesRowSelect(index)))
        .into()
}

/// Build the messages page content for a single tab: toolbar + table +
/// viewer + pagination. The table is a fixed header over a virtualized
/// `List`: only visible rows are laid out, so memory stays flat even with
/// 50k messages per page.
pub fn view(state: &MessagesTabState) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();
    let cached = !matches!(state.mode, MessagesMode::Live);

    let header = widget::scrollable(table_header(state))
        .direction(Direction::Horizontal(Scrollbar::hidden()))
        .id(state.scroll_header_id.clone())
        .on_scroll(Message::MessagesScrollHeader)
        .width(Length::Fill);

    let body = widget::scrollable(
        widget::container(List::new(&state.list_content, move |_index, item| {
            message_row(state, _index, item)
        }))
        .width(Length::Fixed(MESSAGES_TABLE_WIDTH)),
    )
    .direction(Direction::Both {
        vertical: Scrollbar::new(),
        horizontal: Scrollbar::new(),
    })
    .id(state.scroll_table_id.clone())
    .on_scroll(Message::MessagesScrollTable)
    .width(Length::Fill)
    .height(Length::FillPortion(3));

    widget::column::with_capacity(8)
        .push(toolbar(state, cached))
        .push(widget::space().height(spacing.space_s))
        .push(header)
        .push(body)
        .push(widget::space().height(spacing.space_s))
        .push(message_viewer::view(state))
        .push(widget::space().height(spacing.space_s))
        .push(pagination(state, cached))
        .padding(spacing.space_s)
        .height(Length::Fill)
        .into()
}
