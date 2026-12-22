// Copyright (c) 2024, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Cache manager dialog. Lists every cached topic with its on-disk size,
//! shows how full the cache filesystem is, and lets the user delete an
//! individual topic cache. Ported from krust's `cache_manager_dialog.rs`.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::fs;
use std::path::Path;

use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, icon, table};
use cosmic::{Apply, Element};

use crate::app::Message;
use crate::backend::repository::{MessagesRepository, Repository};
use crate::fl;

use fs_extra::dir::get_size;
use humansize::{DECIMAL, format_size};
use sysinfo::Disks;

/// Column categories of the cache topics table.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CacheCategory {
    /// On-disk size of the cached topic.
    #[default]
    DiskUsage,
    /// Name of the connection the topic belongs to.
    Connection,
    /// Name of the cached topic.
    Topic,
}

impl std::fmt::Display for CacheCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DiskUsage => f.write_str(&fl!("disk-usage")),
            Self::Connection => f.write_str(&fl!("connection")),
            Self::Topic => f.write_str(&fl!("topic")),
        }
    }
}

impl table::ItemCategory for CacheCategory {
    fn width(&self) -> Length {
        match self {
            Self::DiskUsage => Length::Fixed(140.0),
            Self::Connection => Length::Fixed(200.0),
            Self::Topic => Length::Fill,
        }
    }
}

/// A single row of the cache topics table.
#[derive(Debug, Clone)]
pub struct CacheRow {
    pub connection_id: isize,
    pub topic_name: String,
    pub connection_name: String,
    pub topic_size: u64,
}

impl table::ItemInterface<CacheCategory> for CacheRow {
    fn get_icon(&self, _category: CacheCategory) -> Option<cosmic::widget::Icon> {
        None
    }

    fn get_text(&self, category: CacheCategory) -> Cow<'static, str> {
        match category {
            CacheCategory::DiskUsage => Cow::Owned(format_size(self.topic_size, DECIMAL)),
            CacheCategory::Connection => Cow::Owned(self.connection_name.clone()),
            CacheCategory::Topic => Cow::Owned(self.topic_name.clone()),
        }
    }

    fn compare(&self, other: &Self, category: CacheCategory) -> Ordering {
        match category {
            CacheCategory::DiskUsage => self.topic_size.cmp(&other.topic_size),
            CacheCategory::Connection => self.connection_name.cmp(&other.connection_name),
            CacheCategory::Topic => self.topic_name.cmp(&other.topic_name),
        }
    }
}

/// Plain, thread-safe result of a cache directory scan. The table model is
/// built on the main thread from this data (see `Message::CacheManagerLoaded`).
#[derive(Debug, Clone)]
pub struct CacheManagerData {
    /// One row per cached topic.
    pub rows: Vec<CacheRow>,
    /// Filesystem holding the cache dir: total capacity.
    pub disk_total: u64,
    /// Filesystem holding the cache dir: used capacity.
    pub disk_used: u64,
    /// Total size of the cache folder.
    pub cache_size: u64,
}

/// State backing the cache manager dialog.
pub struct CacheManagerState {
    /// Filesystem holding the cache dir: total capacity.
    pub disk_total: u64,
    /// Filesystem holding the cache dir: used capacity.
    pub disk_used: u64,
    /// Total size of the cache folder.
    pub cache_size: u64,
    /// One row per cached topic.
    pub table: table::SingleSelectModel<CacheRow, CacheCategory>,
    /// Current sort, if the user clicked a category header.
    pub sort: Option<(CacheCategory, bool)>,
}

impl CacheManagerState {
    /// A fresh, empty state.
    pub fn new() -> Self {
        Self {
            disk_total: 0,
            disk_used: 0,
            cache_size: 0,
            table: table::SingleSelectModel::new(vec![
                CacheCategory::DiskUsage,
                CacheCategory::Connection,
                CacheCategory::Topic,
            ]),
            sort: None,
        }
    }
}

/// Scan the cache directory and build the dialog state. This touches the
/// filesystem and SQLite, so it runs on a worker thread (see the
/// `CacheManagerOpen` / `CacheManagerRefresh` handlers in `app.rs`).
pub fn load(cache_dir: &str) -> CacheManagerData {
    let mut data = CacheManagerData {
        rows: Vec::new(),
        disk_total: 0,
        disk_used: 0,
        cache_size: 0,
    };

    // Disk usage of the filesystem that holds the cache dir. Sort mount
    // points longest-first so the most specific match wins.
    let mut disks = Disks::new_with_refreshed_list();
    disks
        .list_mut()
        .sort_by(|a, b| b.mount_point().as_os_str().cmp(a.mount_point().as_os_str()));
    let cache_path = Path::new(cache_dir);
    if let Some(disk) = disks
        .list()
        .iter()
        .find(|d| cache_path.starts_with(d.mount_point()))
    {
        data.disk_total = disk.total_space();
        data.disk_used = disk.total_space().saturating_sub(disk.available_space());
    }

    // Total size of the cache folder.
    data.cache_size = get_size(cache_dir).unwrap_or(0);

    // One row per cached topic.
    if let Ok(entries) = fs::read_dir(cache_dir) {
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().to_string();
            // Cache files are named `topic_{connection_id}_{topic}.db`; skip
            // anything else so the repository parser never sees junk.
            if !file_name.starts_with("topic_") || !file_name.ends_with(".db") {
                continue;
            }
            let topic_size = get_size(entry.path()).unwrap_or(0);
            let repo = MessagesRepository::from_filename(file_name);
            let connection_id = repo.connection_id;
            let mut repository = Repository::new();
            if let Some(connection) = repository.connection_by_id(connection_id) {
                data.rows.push(CacheRow {
                    connection_id,
                    topic_name: repo.topic_name,
                    connection_name: connection.name,
                    topic_size,
                });
            }
        }
    }

    data
}

/// Fraction of the main-window width the cache manager dialog occupies.
const WIDTH_RATIO: f32 = 0.6;

/// Build the cache manager dialog content.
///
/// `window_width` is the current main-window width in pixels; the dialog
/// takes [`WIDTH_RATIO`] of it and re-lays out as the window resizes.
pub fn view(state: &CacheManagerState, window_width: f32) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();

    // Fraction of the cache filesystem in use, and how much of it is cache.
    let disk_fraction = if state.disk_total > 0 {
        state.disk_used as f32 / state.disk_total as f32
    } else {
        0.0
    };
    let cache_fraction = if state.disk_total > 0 {
        state.cache_size as f32 / state.disk_total as f32
    } else {
        0.0
    };

    let disk_text = format!(
        "{} / {} ({}%)",
        format_size(state.disk_used, DECIMAL),
        format_size(state.disk_total, DECIMAL),
        (disk_fraction * 100.0).round() as u32,
    );
    let cache_text = format!(
        "{} / {} ({}%)",
        format_size(state.cache_size, DECIMAL),
        format_size(state.disk_total, DECIMAL),
        (cache_fraction * 100.0).round() as u32,
    );

    let disk_usage = widget::row::with_capacity(3)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("disk-usage")).width(Length::Fixed(110.0)))
        .push(widget::determinate_linear(disk_fraction).width(Length::Fill))
        .push(widget::text(disk_text));
    let cache_usage = widget::row::with_capacity(3)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::text(fl!("cache-size")).width(Length::Fixed(110.0)))
        .push(widget::determinate_linear(cache_fraction).width(Length::Fill))
        .push(widget::text(cache_text));
    let usage = widget::column::with_capacity(2)
        .spacing(spacing.space_xs)
        .push(disk_usage)
        .push(cache_usage);

    // Selection drives the delete button.
    let has_selection = state.table.item(state.table.active()).is_some();
    let delete_button = widget::tooltip(
        widget::button::icon(icon::from_name("edit-delete-symbolic").size(16)).on_press_maybe(
            if has_selection {
                Some(Message::CacheManagerDelete)
            } else {
                None
            },
        ),
        widget::text(fl!("delete")),
        widget::tooltip::Position::Top,
    );
    let refresh_button = widget::tooltip(
        widget::button::icon(icon::from_name("media-playlist-repeat-symbolic").size(16))
            .on_press(Message::CacheManagerRefresh),
        widget::text(fl!("refresh")),
        widget::tooltip::Position::Top,
    );
    let toolbar = widget::row::with_capacity(2)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center)
        .push(widget::space().width(Length::Fill))
        .push(delete_button)
        .push(refresh_button);

    let cache_table = widget::table(&state.table)
        .on_item_left_click(Message::CacheManagerItemSelect)
        .on_category_left_click(Message::CacheManagerCategorySelect)
        .apply(Element::from);

    let controls = widget::column::with_capacity(3)
        .spacing(spacing.space_s)
        .push(usage)
        .push(toolbar)
        .push(widget::scrollable(cache_table).height(Length::Fixed(300.0)));

    widget::dialog()
        .title(fl!("cache-manager"))
        .width(Length::Fixed((window_width * WIDTH_RATIO).round()))
        .control(controls)
        .primary_action(widget::button::suggested(fl!("ok")).on_press(Message::CloseDialog))
        .into()
}
