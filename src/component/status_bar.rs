// Copyright (C) 2024, 2026 Miguel A. Baldi Hörlle <miguel@baldi.dev>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.
//

//! Alert dialog for displaying arbitrary errors.
//!
//! Inspired by [`relm4_components::alert`], but allows sending the dialog text as part of the
//! `Show` message, and supports displaying only a single button to dismiss.

use std::time::Duration;
use std::time::Instant;

use gtk::prelude::*;
use humanize_duration::prelude::DurationExt;
use relm4::prelude::*;
use relm4::MessageBroker;
use tracing::*;

pub static STATUS_BROKER: MessageBroker<StatusBarMsg> = MessageBroker::new();

#[derive(Debug)]
pub struct StatusBarModel {
    is_loading: bool,
    text: String,
    duration: String,
    start_marker: Option<Instant>,
}

#[derive(Debug, Default)]
pub enum StatusBarMode {
    #[default]
    Info,
    Warning,
    Error,
}

#[derive(Debug)]
pub enum StatusBarMsg {
    Start,
    StartWithInfo {
        text: Option<String>,
        mode: Option<StatusBarMode>,
    },
    StopWithInfo {
        text: Option<String>,
        mode: Option<StatusBarMode>,
    },
}

#[derive(Debug)]
pub enum StatusBarCmd {
    LateHide,
}

#[relm4::component(pub)]
impl Component for StatusBarModel {
    type Widgets = StatusBarWidgets;
    type Init = ();
    type Input = StatusBarMsg;
    type Output = ();
    type CommandOutput = StatusBarCmd;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            gtk::CenterBox {
                set_orientation: gtk::Orientation::Horizontal,
                set_margin_all: 10,
                set_hexpand: true,
                #[wrap(Some)]
                set_start_widget = &gtk::Box {
                    gtk::Spinner {
                        #[watch]
                        set_spinning: model.is_loading,
                    },

                    gtk::Label {
                        #[watch]
                        set_label: model.text.as_str(),
                    },
                },
                #[wrap(Some)]
                set_end_widget = &gtk::Box {
                    gtk::Label {
                        set_halign: gtk::Align::End,
                        #[watch]
                        set_label: model.duration.as_str(),
                    },
                },
            },
            #[name(status_banner)]
            adw::Banner {
                set_title: "",
                set_revealed: false,
                set_use_markup: true,
            }
        },
    }

    fn init(_: (), root: Self::Root, _sender: ComponentSender<Self>) -> ComponentParts<Self> {
        info!("Initializing status bar...");
        let model = StatusBarModel {
            is_loading: false,
            text: String::default(),
            duration: String::default(),
            start_marker: None,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        input: Self::Input,
        sender: ComponentSender<Self>,
        _: &Self::Root,
    ) {
        match input {
            StatusBarMsg::Start => {
                self.is_loading = true;
                self.text = String::default();
                self.duration = String::default();
                self.start_marker = Some(Instant::now());
            }
            StatusBarMsg::StartWithInfo { text, mode } => {
                self.is_loading = true;
                self.duration = String::default();
                self.start_marker = Some(Instant::now());
                let status_mode = mode.unwrap_or_default();
                if let Some(text_info) = text {
                    self.text = text_info.clone();
                    widgets
                        .status_banner
                        .set_title(self.format_status_text(status_mode, text_info).as_str());
                    widgets.status_banner.set_revealed(true);
                }
            }
            StatusBarMsg::StopWithInfo { text, mode } => {
                self.is_loading = false;
                let status_mode = mode.unwrap_or_default();
                let formatted_duration = self
                    .start_marker
                    .unwrap_or_else(Instant::now)
                    .elapsed()
                    .human(humanize_duration::Truncate::Millis);
                self.duration = format!("Took {}", formatted_duration);
                if let Some(text_info) = text {
                    self.text = text_info.clone();
                    widgets
                        .status_banner
                        .set_title(self.format_status_text(status_mode, text_info).as_str());
                    widgets.status_banner.set_revealed(true);
                }
                let command_sender = sender.command_sender().clone();
                gtk::glib::timeout_add_once(Duration::from_secs(2), move || {
                    command_sender.emit(StatusBarCmd::LateHide);
                });
            }
        }
        self.update_view(widgets, sender);
    }
    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            StatusBarCmd::LateHide => {
                widgets.status_banner.set_title("");
                widgets.status_banner.set_revealed(false);
            }
        }
    }
}

impl StatusBarModel {
    fn format_status_text(&self, mode: StatusBarMode, text: String) -> String {
        let markup_text = match mode {
            StatusBarMode::Info => text,
            StatusBarMode::Warning => format!(
                "<span background=\"#ff9900\" foreground=\"#ffffff\">Warning: {}</span>",
                text
            ),
            StatusBarMode::Error => format!(
                "<span foreground=\"#e54b4b\">Error:</span><span> {}</span>",
                text
            ),
        };
        return markup_text;
    }
}
