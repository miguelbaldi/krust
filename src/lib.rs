#![warn(clippy::dbg_macro)]
// Copyright (C) 2024, 2026 Miguel A. Baldi Hörlle <miguel@baldi.dev>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.
//

#![warn(clippy::print_stderr)]
#![warn(clippy::print_stdout)]
#![warn(clippy::todo)]

mod backend;
mod component;
pub mod config;
pub mod encryption;
mod modals;

pub use backend::repository::Repository;
pub use backend::settings::Settings;
pub use component::app::AppModel;
pub use component::app::AppMsg;
pub use component::messages::messages_tab::MessagesSearchAction;

pub const KRUST_QUALIFIER: &str = "io";
pub const KRUST_ORGANIZATION: &str = "miguelbaldi";
pub const KRUST_APPLICATION: &str = "KRust";
pub const APP_ID: &str = "io.miguelbaldi.KRust";
pub const APP_RESOURCE_PATH: &str = "/io/miguelbaldi/KRust/";
pub const APP_NAME: &str = "KRust Kafka Client";
pub const VERSION: &str = env!("VERGEN_GIT_DESCRIBE");
pub const DATE_TIME_FORMAT: &str = "%d/%m/%Y %H:%M:%S";
pub const DATE_TIME_WITH_MILLIS_FORMAT: &str = "%d/%m/%Y %H:%M:%S%.3f";
pub const LOGO_SIZE: i32 = 800;
