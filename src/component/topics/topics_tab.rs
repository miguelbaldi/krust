// Copyright (C) 2024, 2026 Miguel A. Baldi Hörlle <miguel@baldi.dev>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.
//

use std::{cell::RefCell, cmp::Ordering, collections::HashMap};

use crate::backend::repository::KrustTopicCache;
use crate::component::messages::messages_cache_settings_dialog::{
    MessagesCacheSettingsDialogModel, MessagesCacheSettingsDialogMsg,
};
use crate::component::status_bar::StatusBarMode;
use crate::modals::utils::build_confirmation_alert;
use crate::{
    backend::{
        kafka::KafkaBackend,
        repository::{KrustConnection, KrustTopic},
    },
    component::status_bar::{StatusBarMsg, STATUS_BROKER},
    config::ExternalError,
    modals::utils::show_error_alert,
    Repository,
};
use crate::Settings;
use adw::{prelude::*, AlertDialog};
use chrono::{TimeZone, Utc};
use chrono_tz::America;
use gtk::glib::SignalHandlerId;
use relm4::{
    factory::{DynamicIndex, FactoryComponent},
    typed_view::column::{LabelColumn, RelmColumn, TypedColumnView},
    *,
};
use tracing::{debug, error, info};

use super::create_dialog::{CreateTopicDialogModel, CreateTopicDialogMsg, CreateTopicDialogOutput};

relm4::new_action_group!(pub(super) TopicListActionGroup, "topic-list");
relm4::new_stateless_action!(pub(super) FavouriteAction, TopicListActionGroup, "toggle-favourite");

// Table: start
pub struct TopicListItem {
    name: String,
    partition_count: usize,
    favourite: bool,
    cache: Option<KrustTopicCache>,
    timestamp_formatter: String,
    sender: FactorySender<TopicsTabModel>,
    favourite_clicked_handler: RefCell<Option<SignalHandlerId>>,
    cache_clicked_handler: RefCell<Option<SignalHandlerId>>,
}

impl TopicListItem {
    fn new(
        value: KrustTopic,
        timestamp_formatter: String,
        sender: FactorySender<TopicsTabModel>,
    ) -> Self {
        Self {
            name: value.name,
            partition_count: value.partitions.len(),
            favourite: value.favourite.unwrap_or(false),
            cache: value.cached.clone(),
            timestamp_formatter,
            sender,
            favourite_clicked_handler: RefCell::new(None),
            cache_clicked_handler: RefCell::new(None),
        }
    }
}

impl Eq for TopicListItem {}

impl Ord for TopicListItem {
    fn cmp(&self, other: &Self) -> Ordering {
        match PartialOrd::partial_cmp(&self.favourite, &other.favourite) {
            Some(Ordering::Equal) => match PartialOrd::partial_cmp(&self.name, &other.name) {
                Some(Ordering::Equal) => {
                    PartialOrd::partial_cmp(&self.partition_count, &other.partition_count)
                        .expect("Failed to compare partition_count")
                }
                cmp => cmp.expect("Failed to compare name"),
            },
            Some(Ordering::Less) => Ordering::Greater,
            Some(Ordering::Greater) => Ordering::Less,
            cmp => cmp.expect("Failed to compare favourite"),
        }
    }
}

impl PartialEq for TopicListItem {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.partition_count == other.partition_count
            && self.favourite == other.favourite
    }
}

impl PartialOrd for TopicListItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct PartitionCountColumn;

impl LabelColumn for PartitionCountColumn {
    type Item = TopicListItem;
    type Value = usize;

    const COLUMN_NAME: &'static str = "Partitions";

    const ENABLE_SORT: bool = true;
    const ENABLE_RESIZE: bool = true;

    fn get_cell_value(item: &Self::Item) -> Self::Value {
        item.partition_count
    }

    fn format_cell_value(value: &Self::Value) -> String {
        format!("{}", value)
    }
}

struct NameColumn;

impl LabelColumn for NameColumn {
    type Item = TopicListItem;
    type Value = String;

    const COLUMN_NAME: &'static str = "Name";
    const ENABLE_RESIZE: bool = true;
    const ENABLE_EXPAND: bool = true;
    const ENABLE_SORT: bool = true;

    fn get_cell_value(item: &Self::Item) -> Self::Value {
        item.name.clone()
    }

    fn format_cell_value(value: &Self::Value) -> String {
        value.clone()
    }
}

struct FavouriteColumn;

impl RelmColumn for FavouriteColumn {
    type Root = gtk::CheckButton;
    type Widgets = ();
    type Item = TopicListItem;

    const COLUMN_NAME: &'static str = "Favourite";
    const ENABLE_RESIZE: bool = false;
    const ENABLE_EXPAND: bool = false;

    fn setup(_item: &gtk::ListItem) -> (Self::Root, Self::Widgets) {
        let button = gtk::CheckButton::builder()
            .css_name("btn-favourite")
            .build();
        (button, ())
    }

    fn bind(item: &mut Self::Item, _: &mut Self::Widgets, button: &mut Self::Root) {
        button.set_active(item.favourite);
        let topic_name = item.name.clone();
        let sender = item.sender.clone();
        let signal_id = button.connect_toggled(move |b| {
            info!("FavouriteColumn[{}][{}]", &topic_name, b.is_active());
            sender.input(TopicsTabMsg::FavouriteToggled {
                topic_name: topic_name.clone(),
                is_active: b.is_active(),
            });
        });
        item.favourite_clicked_handler = RefCell::new(Some(signal_id));
    }
    fn unbind(item: &mut Self::Item, _: &mut Self::Widgets, button: &mut Self::Root) {
        if let Some(id) = item.favourite_clicked_handler.take() {
            button.disconnect(id);
        };
    }
}
struct CacheColumn;
struct CacheColumnWidgets {
    cache_button: gtk::Button,
}
impl RelmColumn for CacheColumn {
    type Root = gtk::Box;
    type Widgets = CacheColumnWidgets;
    type Item = TopicListItem;

    const COLUMN_NAME: &'static str = "Cache";
    const ENABLE_RESIZE: bool = false;
    const ENABLE_EXPAND: bool = false;

    fn setup(_item: &gtk::ListItem) -> (Self::Root, Self::Widgets) {
        view! {
            root_box = gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 0,
                set_hexpand: true,
                set_vexpand: false,
                set_halign: gtk::Align::Fill,
                set_valign: gtk::Align::Fill,
                set_width_request: 200,
                #[name(cache_button)]
                gtk::Button {
                    set_width_request: 180,
                    add_css_class: "pill",
                    add_css_class: "cache-pill",
                    add_css_class: "suggested-action",
                    set_visible: false,
                }
            }
        }
        (root_box, CacheColumnWidgets { cache_button })
    }

    fn bind(item: &mut Self::Item, widgets: &mut Self::Widgets, _box: &mut Self::Root) {
        if let Some(cache) = item.cache.clone() {
            widgets
                .cache_button
                .set_label(&cache.fetch_mode.to_string());
            let formatted = format!(
                "Last update {}",
                Utc.timestamp_millis_opt(cache.last_updated.unwrap_or_default())
                    .unwrap()
                    .with_timezone(&America::Sao_Paulo)
                    .format(&item.timestamp_formatter)
            );

            let sender = item.sender.clone();
            let signal_id = widgets.cache_button.connect_clicked(move |_btn| {
                sender.input(TopicsTabMsg::CacheClicked {
                    connection_id: cache.connection_id,
                    topic_name: cache.topic_name.clone(),
                });
            });
            item.cache_clicked_handler = RefCell::new(Some(signal_id));

            widgets.cache_button.set_tooltip(&formatted);
            widgets.cache_button.set_visible(true);
        } else {
            widgets.cache_button.set_visible(false);
        }
    }
    fn unbind(item: &mut Self::Item, widgets: &mut Self::Widgets, _box: &mut Self::Root) {
        if let Some(id) = item.cache_clicked_handler.take() {
            widgets.cache_button.disconnect(id);
        };
    }
}
// Table: end

pub struct TopicsTabInit {
    pub connection: KrustConnection,
}

pub struct TopicsTabModel {
    pub current: Option<KrustConnection>,
    pub topics_wrapper: TypedColumnView<TopicListItem, gtk::SingleSelection>,
    pub create_topic: Controller<CreateTopicDialogModel>,
    pub confirmation_alert: AlertDialog,
    pub selected_topic_name: Option<String>,
    pub cache_settings_dialog: Controller<MessagesCacheSettingsDialogModel>,
}

#[derive(Debug)]
pub enum TopicsTabMsg {
    List(KrustConnection),
    OpenTopic(u32),
    Search(String),
    FavouriteToggled {
        topic_name: String,
        is_active: bool,
    },
    ToggleFavouritesFilter(bool),
    RefreshTopics,
    CreateTopic,
    DeleteTopic,
    ConfirmDeleteTopic,
    Ignore,
    SelectTopic(u32),
    CacheClicked {
        connection_id: isize,
        topic_name: String,
    },
}

#[derive(Debug)]
pub enum TopicsTabOutput {
    OpenMessagesPage(KrustConnection, KrustTopic),
    HandleError(KrustConnection, bool),
}

#[derive(Debug)]
pub enum CommandMsg {
    ListFinished(Vec<KrustTopic>),
    ShowError(ExternalError),
    DeleteTopicResult,
}

impl TopicsTabModel {
    fn fetch_persited_topics(&self) -> Result<HashMap<String, KrustTopic>, ExternalError> {
        let result = if let Some(conn) = self.current.clone() {
            let mut repo = Repository::new();
            let topics = repo
                .find_topics_by_connection(conn.id.expect("No connection ID"))
                .expect("Failed to find topics");
            debug!("fetch_persited_topics::{:?}", topics);
            topics
                .into_iter()
                .map(|t| (t.name.clone(), t.clone()))
                .collect::<HashMap<_, _>>()
        } else {
            HashMap::new()
        };
        Ok(result)
    }
}

#[relm4::factory(pub)]
impl FactoryComponent for TopicsTabModel {
    type Init = TopicsTabInit;
    type Input = TopicsTabMsg;
    type Output = TopicsTabOutput;
    type CommandOutput = CommandMsg;
    type ParentWidget = adw::TabView;

    view! {
        #[root]
        #[name(root)]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_hexpand: true,
            set_vexpand: true,
            gtk::CenterBox {
                set_orientation: gtk::Orientation::Horizontal,
                set_margin_all: 10,
                set_hexpand: true,
                #[wrap(Some)]
                set_start_widget = &gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    #[name(topics_search_entry)]
                    gtk::SearchEntry {
                        set_width_chars: 50,
                        connect_search_changed[sender] => move |entry| {
                            sender.clone().input(TopicsTabMsg::Search(entry.text().to_string()));
                        },
                    },
                    #[name(btn_cache_toggle)]
                    gtk::ToggleButton {
                        set_margin_start: 5,
                        set_label: "Favourites",
                        add_css_class: "krust-toggle",
                        connect_toggled[sender] => move |btn| {
                            sender.input(TopicsTabMsg::ToggleFavouritesFilter(btn.is_active()));
                        },
                    },
                },
                #[wrap(Some)]
                set_end_widget = &gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    #[name(btn_create_topic)]
                    gtk::Button {
                        set_tooltip_text: Some("Create topic"),
                        set_icon_name: "list-add-symbolic",
                        set_margin_start: 5,
                        connect_clicked[sender] => move |_| {
                            info!("Create topic");
                            sender.input(TopicsTabMsg::CreateTopic);
                        },
                    },
                    #[name(btn_delete_topic)]
                    gtk::Button {
                        set_tooltip_text: Some("Delete selected topic"),
                        set_icon_name: "edit-delete-symbolic",
                        set_margin_start: 5,
                        add_css_class: "krust-destroy",
                        connect_clicked[sender] => move |_| {
                            sender.input(TopicsTabMsg::DeleteTopic);
                        },
                    },
                    #[name(btn_refresh)]
                    gtk::Button {
                        set_icon_name: "media-playlist-repeat-symbolic",
                        set_margin_start: 5,
                        connect_clicked[sender] => move |_| {
                            sender.input(TopicsTabMsg::RefreshTopics);
                        },
                    },
                },
            },
            #[name(topics_scrolled_windows)]
            gtk::ScrolledWindow {
                set_vexpand: true,
                set_hexpand: true,
                set_propagate_natural_width: true,
                set_vscrollbar_policy: gtk::PolicyType::Always,
                self.topics_wrapper.view.clone() -> gtk::ColumnView {
                    set_vexpand: true,
                    set_hexpand: true,
                    set_show_row_separators: true,
                }
            }
        }
    }

    fn init_model(current: Self::Init, _index: &DynamicIndex, sender: FactorySender<Self>) -> Self {
        // Initialize the ListView wrapper
        let mut view_wrapper = TypedColumnView::<TopicListItem, gtk::SingleSelection>::new();
        view_wrapper.append_column::<FavouriteColumn>();
        view_wrapper.append_column::<NameColumn>();
        view_wrapper.append_column::<PartitionCountColumn>();
        view_wrapper.append_column::<CacheColumn>();

        // Add a filter and disable it
        view_wrapper.add_filter(|item| item.favourite);
        view_wrapper.set_filter_status(0, false);
        let connection = current.connection.clone();

        let create_topic = CreateTopicDialogModel::builder()
            .launch(Some(connection.clone()))
            .forward(sender.input_sender(), |msg| match msg {
                CreateTopicDialogOutput::RefreshTopics => TopicsTabMsg::RefreshTopics,
            });

        let confirmation_alert = build_confirmation_alert(
            "Delete".to_string(),
            "Are you sure you want to delete the topic?".to_string(),
        );
        let snd: FactorySender<TopicsTabModel> = sender.clone();
        confirmation_alert.connect_response(Some("cancel"), move |_, _| {
            snd.input(TopicsTabMsg::Ignore);
        });
        let snd: FactorySender<TopicsTabModel> = sender.clone();
        confirmation_alert.connect_response(Some("confirm"), move |_, _| {
            snd.input(TopicsTabMsg::ConfirmDeleteTopic);
        });

        let cache_settings_dialog = MessagesCacheSettingsDialogModel::builder()
            //.transient_for(main_application())
            .launch((connection.clone(), None))
            .detach();

        let model = TopicsTabModel {
            current: Some(connection),
            topics_wrapper: view_wrapper,
            create_topic,
            confirmation_alert,
            selected_topic_name: None,
            cache_settings_dialog,
        };

        let topics_view = &model.topics_wrapper.view;
        let snd: FactorySender<TopicsTabModel> = sender.clone();
        topics_view.connect_activate(move |_view, idx| {
            snd.input(TopicsTabMsg::OpenTopic(idx));
        });
        let snd: FactorySender<TopicsTabModel> = sender.clone();
        topics_view
            .model()
            .expect("Failed to get model")
            .connect_selection_changed(move |selection_model, _i, _j| {
                let size = selection_model.selection().size();
                if size == 1 {
                    let selected = selection_model.selection().minimum();
                    info!("messages_view::selection_changed[{}]", selected);
                    snd.input(TopicsTabMsg::SelectTopic(selected));
                }
            });
        sender.input(TopicsTabMsg::RefreshTopics);
        model
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: TopicsTabMsg,
        sender: FactorySender<Self>,
    ) {
        match msg {
            TopicsTabMsg::CacheClicked {
                connection_id,
                topic_name,
            } => {
                info!("CacheClicked::{}::{}", connection_id, &topic_name);

                self.cache_settings_dialog
                    .emit(MessagesCacheSettingsDialogMsg::ShowReadonly { topic_name });
            }
            TopicsTabMsg::Ignore => {}
            TopicsTabMsg::SelectTopic(idx) => {
                let item = self
                    .topics_wrapper
                    .get_visible(idx)
                    .expect("Failed to get item at index");
                let topic_name = item.borrow().name.clone();
                self.selected_topic_name = Some(topic_name);
            }
            TopicsTabMsg::RefreshTopics => {
                if let Some(connection) = self.current.clone() {
                    sender.input(TopicsTabMsg::List(connection));
                }
            }
            TopicsTabMsg::CreateTopic => {
                self.create_topic.emit(CreateTopicDialogMsg::Show);
            }
            TopicsTabMsg::ConfirmDeleteTopic => {
                info!("deleting topic {:?}", self.selected_topic_name.clone());
                let connection = self.current.clone().expect("No current connection");
                if let Some(topic_name) = self.selected_topic_name.clone() {
                    sender.oneshot_command(async move {
                        let kafka = KafkaBackend::new(&connection);
                        let result = kafka.delete_topic(topic_name).await;
                        match result {
                            Err(e) => CommandMsg::ShowError(e),
                            Ok(_) => CommandMsg::DeleteTopicResult,
                        }
                    })
                }
            }
            TopicsTabMsg::DeleteTopic => {
                self.confirmation_alert.present(Some(&widgets.root));
            }
            TopicsTabMsg::Search(term) => {
                self.topics_wrapper.clear_filters();
                let search_term = term.clone();
                self.topics_wrapper
                    .add_filter(move |item| item.name.contains(search_term.as_str()));
            }
            TopicsTabMsg::List(conn) => {
                STATUS_BROKER.send(StatusBarMsg::StartWithInfo {
                    text: Some("Connecting...".to_string()),
                    mode: None,
                });
                self.topics_wrapper.clear();
                self.current = Some(conn.clone());
                let result_topics_map = self.fetch_persited_topics();
                let output = sender.output_sender().clone();
                match result_topics_map {
                    Ok(topics_map) => {
                        sender.oneshot_command(async move {
                            let kafka = KafkaBackend::new(&conn);
                            info!("Trying to list topics...");
                            let topics_result = kafka.list_topics().await;
                            match topics_result {
                                Ok(mut topics) => {
                                    for topic in topics.iter_mut() {
                                        if let Some(t) = topics_map.get(&topic.name) {
                                            debug!("found topic: {:?}", t);
                                            topic.favourite = t.favourite;
                                            topic.cached.clone_from(&t.cached);
                                        }
                                    }
                                    STATUS_BROKER.send(StatusBarMsg::StopWithInfo {
                                        text: Some("Topics listed!".to_string()),
                                        mode: None,
                                    });
                                    CommandMsg::ListFinished(topics)
                                }
                                Err(error) => {
                                    STATUS_BROKER.send(StatusBarMsg::StopWithInfo {
                                        text: Some(
                                            format!("Problem listing topics {}", error).to_string(),
                                        ),
                                        mode: Some(StatusBarMode::Error),
                                    });
                                    output.emit(TopicsTabOutput::HandleError(conn.clone(), true));
                                    let display_error = if let ExternalError::KafkaUnexpectedError(
                                        rdkafka::error::KafkaError::MetadataFetch(_),
                                    ) = &error
                                    {
                                        ExternalError::DisplayError(
                                            "connecting".to_string(),
                                            "kafka broker unreachable".to_string(),
                                        )
                                    } else {
                                        error
                                    };
                                    CommandMsg::ShowError(display_error)
                                }
                            }
                        });
                    }
                    Err(err) => {
                        STATUS_BROKER.send(StatusBarMsg::StopWithInfo {
                            text: Some(format!("Problem listing topics {}", err).to_string()),
                            mode: Some(StatusBarMode::Error),
                        });
                        sender
                            .output_sender()
                            .emit(TopicsTabOutput::HandleError(conn.clone(), true));
                        sender.command_sender().emit(CommandMsg::ShowError(err));
                    }
                };
            }
            TopicsTabMsg::OpenTopic(idx) => {
                let item = self
                    .topics_wrapper
                    .get_visible(idx)
                    .expect("Failed to get item at index");
                let conn_id = self.current.as_ref().and_then(|c| c.id);
                let connection = self.current.clone();
                let topic = KrustTopic {
                    connection_id: conn_id,
                    name: item.borrow().name.clone(),
                    cached: None,
                    partitions: vec![],
                    total: None,
                    favourite: None,
                };
                sender
                    .output(TopicsTabOutput::OpenMessagesPage(
                        connection.expect("Failed to get connection"),
                        topic,
                    ))
                    .expect("Failed to send open messages output");
            }
            TopicsTabMsg::FavouriteToggled {
                topic_name,
                is_active,
            } => {
                info!("topic {} favourite toggled {}", topic_name, is_active);
                let conn_id = self
                    .current
                    .clone()
                    .expect("No current connection")
                    .id
                    .unwrap_or_default();
                let mut repo = Repository::new();
                let mut topic = repo.find_topic(conn_id, &topic_name);
                info!("persisted topic::{:?}", &topic);
                if let Some(topic) = topic.as_mut() {
                    topic.favourite = Some(is_active);
                    repo.save_topic(conn_id, topic)
                        .expect("Failed to save topic");
                } else if is_active {
                    let topic = KrustTopic {
                        connection_id: Some(conn_id),
                        name: topic_name.clone(),
                        cached: None,
                        partitions: vec![],
                        total: None,
                        favourite: Some(is_active),
                    };
                    repo.save_topic(conn_id, &topic)
                        .expect("Failed to save new topic");
                }
                //sender.input(TopicsTabMsg::List(self.current.clone().unwrap()));
            }
            TopicsTabMsg::ToggleFavouritesFilter(is_active) => {
                if is_active {
                    self.topics_wrapper.clear_filters();
                    self.topics_wrapper.add_filter(|item| item.favourite);
                } else {
                    self.topics_wrapper.clear_filters();
                }
            }
        };

        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: FactorySender<Self>,
    ) {
        match message {
            CommandMsg::ListFinished(topics) => {
                self.topics_wrapper.clear();
                let settings = Settings::read().unwrap_or_default();
                let timestamp_formatter = settings.timestamp_formatter();
                for topic in topics.into_iter().filter(|t| !t.name.starts_with("__")) {
                    let snd = sender.clone();
                    self.topics_wrapper.insert_sorted(
                        TopicListItem::new(topic, timestamp_formatter.clone(), snd),
                        |a, b| a.cmp(b),
                    );
                }
                let vadj = widgets.topics_scrolled_windows.vadjustment();
                info!(
                    "vertical scroll adjustment: upper={}, lower={}, page_size={}",
                    vadj.upper(),
                    vadj.lower(),
                    vadj.page_size()
                );
                let scroll_result = widgets
                    .topics_scrolled_windows
                    .emit_scroll_child(gtk::ScrollType::Start, false);
                let vadj = widgets.topics_scrolled_windows.vadjustment();
                info!(
                    "vertical scroll adjustment after: upper={}, lower={}, page_size={}::{}",
                    vadj.upper(),
                    vadj.lower(),
                    vadj.page_size(),
                    scroll_result
                );
                STATUS_BROKER.send(StatusBarMsg::StopWithInfo {
                    text: Some("Topics listed!".to_string()),
                    mode: Some(StatusBarMode::Info),
                });
            }
            CommandMsg::ShowError(error) => {
                let error_message = format!("{}", error);
                error!(error_message);
                show_error_alert(&widgets.root, error_message);
            }
            CommandMsg::DeleteTopicResult => {
                sender.input(TopicsTabMsg::RefreshTopics);
            }
        }
    }
}
