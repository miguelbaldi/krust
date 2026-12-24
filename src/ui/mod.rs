// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! UI layer built on libcosmic widgets.
//!
//! Screens are driven by [`crate::app::AppModel`]; background work lives in
//! [`crate::backend`] and reports progress through
//! [`crate::backend::tasks::TASK_EVENTS`].

pub mod cache_manager_dialog;
pub mod cache_settings_dialog;
pub mod connection_dialog;
pub mod connections;
pub mod create_topic_dialog;
pub mod datetime_input;
pub mod dialogs;
pub mod line_number;
pub mod message_viewer;
pub mod messages;
pub mod send_dialog;
pub mod settings_dialog;
pub mod status_bar;
pub mod tab_bar;
pub mod task_manager;
pub mod text_box;
pub mod topics;
