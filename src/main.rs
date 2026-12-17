// Copyright (c) 2024, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

mod app;
mod backend;
mod i18n;
mod key_bind;
mod ui;

use tracing::*;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter;
use tracing_subscriber::prelude::*;
use tracing_tree::HierarchicalLayer;

fn main() -> cosmic::iced::Result {
    // Get the system's preferred languages.
    let requested_languages = i18n_embed::DesktopLanguageRequester::requested_languages();

    // Enable localizations to be applied.
    i18n::init(&requested_languages);

    // Trace our own crate; honor RUST_LOG for everything else. An empty
    // EnvFilter denies everything when RUST_LOG is unset, so seed a default
    // directive to keep our logs visible.
    let filter = filter::Targets::new().with_target("krust", Level::TRACE);
    tracing_subscriber::registry()
        .with(HierarchicalLayer::new(2))
        .with(
            EnvFilter::from_default_env()
                .add_directive("krust=trace".parse().expect("valid directive")),
        )
        .with(filter)
        .init();

    info!("starting krust v{}", backend::VERSION);

    // Window geometry persisted from the previous run.
    let state = backend::config::State::read().unwrap_or_default();
    // Theme preference persisted from the previous run.
    let persisted_settings = backend::settings::Settings::read().unwrap_or_default();
    let settings = cosmic::app::Settings::default()
        .theme(app::theme_for(persisted_settings.theme))
        .size(cosmic::iced::Size::new(
            state.width as f32,
            state.height as f32,
        ))
        .size_limits(
            cosmic::iced::Limits::NONE
                .min_width(360.0)
                .min_height(180.0),
        );

    // Initialize the database before the UI starts.
    let mut repository = backend::repository::Repository::new();
    repository.init().expect("unable to initialize database");

    // Starts the application's event loop with the persisted window state as flags.
    cosmic::app::run::<app::AppModel>(settings, state)
}
