// Copyright (C) 2024, 2026 Miguel A. Baldi Hörlle <miguel@baldi.dev>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.
//

use adw::{prelude::*, AlertDialog};
use relm4::{
    factory::{DynamicIndex, FactoryComponent},
    main_application, FactorySender,
};
use tracing::info;

use crate::{
    backend::repository::{KrustConnection, KrustConnectionSecurityType},
    modals::utils::build_confirmation_alert,
    Repository,
};

#[derive(Debug, Clone)]
pub enum KrustConnectionMsg {
    Connect,
    Disconnect,
    Edit(DynamicIndex),
    Remove,
    Refresh,
}

#[derive(Debug)]
pub enum KrustConnectionOutput {
    Add,
    Edit(DynamicIndex, KrustConnection),
    Remove(DynamicIndex, KrustConnection),
    ShowTopics(KrustConnection),
}

#[derive(Debug, Clone, Default)]
pub struct ConnectionListModel {
    pub id: Option<isize>,
    pub name: String,
    pub brokers_list: String,
    pub security_type: KrustConnectionSecurityType,
    pub sasl_mechanism: Option<String>,
    pub sasl_username: Option<String>,
    pub sasl_password_encrypted: Option<String>,
    pub color: Option<String>,
    pub timeout: Option<isize>,
    pub is_connected: bool,
    pub confirm_delete_alert: AlertDialog,
    pub selected: Option<DynamicIndex>,
}

impl From<&mut ConnectionListModel> for KrustConnection {
    fn from(value: &mut ConnectionListModel) -> Self {
        KrustConnection {
            id: value.id,
            name: value.name.clone(),
            brokers_list: value.brokers_list.clone(),
            security_type: value.security_type.clone(),
            sasl_mechanism: value.sasl_mechanism.clone(),
            sasl_username: value.sasl_username.clone(),
            sasl_password_encrypted: value.sasl_password_encrypted.clone(),
            color: value.color.clone(),
            timeout: value.timeout,
        }
    }
}
#[relm4::factory(pub)]
impl FactoryComponent for ConnectionListModel {
    type Init = KrustConnection;
    type Input = KrustConnectionMsg;
    type Output = KrustConnectionOutput;
    type CommandOutput = ();
    type ParentWidget = gtk::ListBox;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: 10,

            #[name(connect_button)]
            gtk::ToggleButton {
                set_label: "Connect",
                add_css_class: "krust-toggle",
                connect_toggled[sender] => move |btn| {
                    if btn.is_active() {
                        sender.input(KrustConnectionMsg::Connect);
                    } else {
                        sender.input(KrustConnectionMsg::Disconnect);
                    }
                },
            },
            gtk::Button {
                set_tooltip_text: Some("Edit connection"),
                set_icon_name: "emblem-system-symbolic",
                add_css_class: "circular",
                connect_clicked[sender, index] => move |_| {
                    sender.input(KrustConnectionMsg::Edit(index.clone()));
                },
            },
            gtk::Button {
                set_tooltip_text: Some("Delete connection"),
                set_icon_name: "edit-delete-symbolic",
                add_css_class: "circular",
                connect_clicked[sender] => move |_| {
                    sender.input(KrustConnectionMsg::Remove);
                },
            },
            #[name(label)]
            gtk::Label {
                #[watch]
                set_label: &self.name,
                set_tooltip_text: Some(&self.name),
                set_width_chars: 3,
            },
        }
    }

    fn init_model(conn: Self::Init, index: &DynamicIndex, sender: FactorySender<Self>) -> Self {
        let confirm_delete_alert = build_confirmation_alert(
            "Delete".to_string(),
            "Are you sure you want to delete the connection?".to_string(),
        );
        let snd = sender.clone();
        let index = index.clone();
        let connection = conn.clone();
        confirm_delete_alert.connect_response(Some("confirm"), move |_, _| {
            snd.output(KrustConnectionOutput::Remove(
                index.clone(),
                connection.clone(),
            ))
            .expect("Failed to send remove output");
            //snd.input(KrustConnectionMsg::ConfirmRemove);
        });
        Self {
            id: conn.id,
            name: conn.name,
            brokers_list: conn.brokers_list,
            security_type: conn.security_type,
            sasl_mechanism: conn.sasl_mechanism,
            sasl_username: conn.sasl_username,
            sasl_password_encrypted: conn.sasl_password_encrypted,
            color: conn.color,
            timeout: conn.timeout,
            is_connected: false,
            confirm_delete_alert,
            selected: None,
        }
    }
    fn post_view(&self, widgets: &mut Self::Widgets) {}
    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Self::Input,
        sender: FactorySender<Self>,
    ) {
        match msg {
            KrustConnectionMsg::Connect => {
                let mut conn = Repository::new();
                let conn = conn
                    .connection_by_id(self.id.unwrap())
                    .expect("Failed to get connection by ID");
                let css_provider = gtk::CssProvider::new();
                let color = conn
                    .color
                    .clone()
                    .unwrap_or("rgb(183, 243, 155)".to_string());
                let color = color.as_str();
                let css_class = format!("custom_color_{}", self.id.expect("Failed to get ID"));
                css_provider.load_from_string(
                    format!(".{} {{ background: {};}}", css_class, color).as_str(),
                );
                let display = widgets.connect_button.display();
                gtk::style_context_add_provider_for_display(
                    &display,
                    &css_provider,
                    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
                );
                widgets.connect_button.add_css_class(&css_class);
                info!("Connect request for {}", self.name);
                self.is_connected = true;
                let conn: KrustConnection = self.into();
                sender
                    .output(KrustConnectionOutput::ShowTopics(conn))
                    .expect("Failed to send show topics output");
            }
            KrustConnectionMsg::Disconnect => {
                info!("Disconnect request for {}", self.name);
                let css_class = format!("custom_color_{}", self.id.unwrap());
                widgets.connect_button.remove_css_class(&css_class);
                widgets.connect_button.set_active(false);
                self.is_connected = false;
            }
            KrustConnectionMsg::Edit(index) => {
                info!("Edit request for {}", self.name);
                sender
                    .output(KrustConnectionOutput::Edit(index, self.into()))
                    .expect("Failed to send edit output");
            }
            KrustConnectionMsg::Remove => {
                info!("Delete request for {}", self.name);
                let main_window = main_application()
                    .active_window()
                    .expect("No active window found");
                self.confirm_delete_alert.present(Some(&main_window));
            }
            KrustConnectionMsg::Refresh => {
                widgets.label.set_label(&self.name);
                if self.is_connected {
                    let css_provider = gtk::CssProvider::new();
                    let color = self
                        .color
                        .clone()
                        .unwrap_or("rgb(183, 243, 155)".to_string());
                    let color = color.as_str();
                    let css_class = format!("custom_color_{}", self.id.expect("Failed to get ID"));
                    css_provider.load_from_string(
                        format!(".{} {{ background: {};}}", css_class, color).as_str(),
                    );
                    let display = widgets.connect_button.display();
                    gtk::style_context_add_provider_for_display(
                        &display,
                        &css_provider,
                        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
                    );
                    widgets.connect_button.remove_css_class(&css_class);
                    widgets.connect_button.add_css_class(&css_class);
                } else {
                    sender.input_sender().emit(KrustConnectionMsg::Disconnect);
                };
            }
        }
    }
}
