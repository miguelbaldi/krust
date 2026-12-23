// Copyright (c) 2024, 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

pub(crate) mod config;
pub(crate) mod kafka;
pub(crate) mod repository;
pub(crate) mod settings;
pub(crate) mod tasks;
pub(crate) mod worker;

pub const KRUST_QUALIFIER: &str = "io";
pub const KRUST_ORGANIZATION: &str = "miguelbaldi";
pub const KRUST_APPLICATION: &str = "KRust";
pub const DATE_TIME_FORMAT: &str = "%d/%m/%Y %H:%M:%S";
pub const DATE_TIME_WITH_MILLIS_FORMAT: &str = "%d/%m/%Y %H:%M:%S%.3f";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
