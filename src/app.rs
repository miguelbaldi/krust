// Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use futures::SinkExt;
use tracing::*;

use cosmic::iced::widget::{
    operation::AbsoluteOffset,
    scrollable::{Viewport, scroll_to},
};
use cosmic::iced::{Alignment, Event, Length, Subscription, event, futures, keyboard, window};
use cosmic::prelude::*;
use cosmic::widget::Widget as _;
use cosmic::widget::context_drawer;
use cosmic::widget::menu::action::MenuAction as _;
use cosmic::widget::{self, about::About, icon, menu, nav_bar, segmented_button, table};
use cosmic_text::Edit as _;

use rdkafka::error::KafkaError;

use crate::backend::config::{ExternalError, State};
use crate::backend::kafka::{KafkaBackend, KafkaFetch};
use crate::backend::repository::{
    KrustConnection, KrustConnectionSecurityType, KrustHeader, KrustMessage, KrustTopic,
    KrustTopicCache, MessagesSearchOrder, Repository, SearchScope,
};
use crate::backend::settings::{AppTheme, MESSAGE_COLUMNS, MessagesSortOrder, Settings};
use crate::backend::tasks::Task as BackendTask;
use crate::backend::tasks::{TASK_EVENTS, TaskEvent, TaskVariant, emit as emit_task};
use crate::backend::worker::{
    MessagesCleanupRequest, MessagesMode, MessagesRequest, MessagesResponse,
    MessagesTotalCounterRequest, MessagesWorker,
};
use crate::fl;
use crate::key_bind;
use crate::ui::cache_manager_dialog::{self, CacheCategory, CacheManagerData, CacheManagerState};
use crate::ui::cache_settings_dialog::{self, CacheSettingsForm, CacheSettingsFormMessage};
use crate::ui::connection_dialog::{self, ConnectionForm, ConnectionFormMessage};
use crate::ui::connections;
use crate::ui::create_topic_dialog::{self, CreateTopicForm, CreateTopicFormMessage};
use crate::ui::dialogs::{ConfirmAction, DialogKind};
use crate::ui::message_viewer;
use crate::ui::messages::{
    self, AVAILABLE_PAGE_SIZES, CopyFormat, MessageCategory, MessageRow, MessagesTabKey,
    MessagesTabState,
};
use crate::ui::send_dialog::{self, SendForm, SendFormMessage};
use crate::ui::settings_dialog;
use crate::ui::text_box;
use crate::ui::topics::{self, TopicCategory, TopicRow, TopicsTabState};
use crate::ui::{status_bar, task_manager};
use tokio_util::sync::CancellationToken;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const APP_ICON: &[u8] = include_bytes!("../resources/icons/hicolor/scalable/apps/icon.svg");

/// Completed tasks and status banners linger for this long before being
/// removed; krust used 2-second glib timeouts for both.
const LINGER: Duration = Duration::from_secs(2);

/// The application model stores app-specific state used to describe its interface and
/// drive its logic.
pub struct AppModel {
    /// Application state which is managed by the COSMIC runtime.
    core: cosmic::Core,
    /// Display a context drawer with the designated page if defined.
    context_page: ContextPage,
    /// The about page for this app.
    about: About,
    /// Contains items assigned to the nav bar panel.
    nav: nav_bar::Model,
    /// Key bindings for the application's menu bar.
    key_binds: HashMap<menu::KeyBind, MenuAction>,
    /// Last known keyboard modifiers, tracked globally (cosmic-files
    /// pattern) so modifier-based row clicks resolve ctrl/shift selection.
    modifiers: keyboard::Modifiers,
    /// Topic name recorded from the last right-click on a messages tab or
    /// topics-table row; target of the "Copy topic name" context-menu item.
    context_topic_name: Option<String>,
    /// Kafka connections known to the local database.
    connections: Vec<KrustConnection>,
    /// State of the add/edit connection dialog.
    connection_form: ConnectionForm,
    /// Ids of the connections currently marked as connected.
    connected: Vec<isize>,
    /// Topics tabs, one per connected connection.
    topics_tabs: segmented_button::SingleSelectModel,
    /// Per-tab topics state, keyed by connection id.
    topics_states: HashMap<isize, TopicsTabState>,
    /// Messages tabs, one per open topic.
    messages_tabs: segmented_button::SingleSelectModel,
    /// Per-tab messages state, keyed by (connection id, topic name).
    messages_states: HashMap<(isize, String), MessagesTabState>,
    /// State of the create topic dialog.
    create_topic_form: CreateTopicForm,
    /// Connection the create topic dialog acts on.
    create_topic_connection: Option<isize>,
    /// State of the send messages dialog.
    send_form: Option<SendForm>,
    /// State of the cache settings dialog.
    cache_settings_form: Option<CacheSettingsForm>,
    /// State of the cache manager dialog.
    cache_manager: Option<CacheManagerState>,
    /// User settings from the backend settings file.
    settings: Settings,
    /// The dialog currently shown in the center of the window, if any.
    dialog: Option<DialogKind>,
    /// Background tasks and their progress.
    tasks: Vec<task_manager::TaskState>,
    /// Whether the task list in the sidebar is expanded.
    show_tasks: bool,
    /// Status bar state; `None` while idle, when the row is hidden.
    status: Option<status_bar::State>,
    /// Last known window size, persisted on exit.
    window_size: (f32, f32),
}

/// Messages emitted by the application and its widgets.
#[derive(Debug, Clone)]
pub enum Message {
    /// Open a URL in the default browser.
    LaunchUrl(String),
    /// Toggle the context drawer to the given page.
    ToggleContextPage(ContextPage),
    /// An event emitted by the backend task system.
    TaskEvent(TaskEvent),
    /// Remove a task after its linger timeout.
    TaskRemove { id: String },
    /// Cancel a running task.
    TaskCancel { id: String },
    /// Expand or collapse the task list.
    ToggleTasks,
    /// The keyboard modifiers changed; tracked globally so modifier-based
    /// row clicks (ctrl/shift selection) can be resolved.
    ModifiersChanged(keyboard::Modifiers),
    /// Hide the status banner after its linger timeout.
    StatusHideBanner,
    /// Open a dialog.
    OpenDialog(DialogKind),
    /// Close the current dialog.
    CloseDialog,
    /// Toggle the connected state of a connection.
    ToggleConnection { id: isize, connected: bool },
    /// A message from the connection dialog's controls.
    ConnectionForm(ConnectionFormMessage),
    /// Confirm an action from a confirmation dialog.
    ConfirmAction(ConfirmAction),
    /// A topics tab was activated.
    TopicsTabActivate(segmented_button::Entity),
    /// A topics table row was clicked.
    TopicsItemSelect(table::Entity),
    /// A topics row was double-clicked.
    TopicsOpenTopic(table::Entity),
    /// Right-click on a topics-table row: records the row's topic as the
    /// copy target for the context menu.
    TopicsItemRightClick(table::Entity),
    /// A topics table category header was clicked.
    TopicsCategorySelect(TopicCategory),
    /// The topics search field changed.
    TopicsSearch(String),
    /// The favourites-only filter was toggled.
    TopicsToggleFavouritesFilter(bool),
    /// Toggle the favourite state of the selected topic.
    TopicsToggleFavourite,
    /// Open the create topic dialog.
    TopicsCreateTopic,
    /// A message from the create topic dialog.
    CreateTopicForm(CreateTopicFormMessage),
    /// Delete the selected topic (after confirmation).
    TopicsDeleteTopic,
    /// Refresh the topics of the active tab.
    TopicsRefresh,
    /// The topics of a connection were listed.
    TopicsListed {
        connection_id: isize,
        topics: Vec<KrustTopic>,
    },
    /// Listing or operating on a connection's topics failed.
    TopicsError {
        connection_id: isize,
        message: String,
        disconnect: bool,
    },
    /// Creating a topic finished.
    TopicCreated {
        connection_id: isize,
        error: Option<String>,
    },
    /// A topic was deleted.
    TopicDeleted { connection_id: isize },
    /// A topic operation other than listing failed.
    TopicError { message: String },
    /// A messages tab was activated.
    MessagesTabActivate(segmented_button::Entity),
    /// The close button of a messages tab was pressed.
    MessagesTabClose(segmented_button::Entity),
    /// Right-click on a messages tab: records the tab's topic as the copy
    /// target for the context menu.
    MessagesTabContext(segmented_button::Entity),
    /// Wayland surface action for the messages tab bar's native context-menu
    /// popups. Re-published by the update arm as `cosmic::Action::Surface`,
    /// which the cosmic runtime intercepts to create or destroy popups.
    Surface(cosmic::surface::Action<Message>),
    /// A messages table row was clicked.
    MessagesRowSelect(usize),
    /// Select all visible messages rows (Ctrl+A).
    MessagesSelectAll,
    /// A messages table category header was clicked.
    MessagesCategorySelect(MessageCategory),
    /// The messages table header was scrolled horizontally.
    MessagesScrollHeader(Viewport),
    /// The messages table body was scrolled horizontally.
    MessagesScrollTable(Viewport),
    /// The messages search field changed.
    MessagesSearch(String),
    /// The clear button of the messages search field was pressed: clears the
    /// query and rebuilds the list.
    MessagesSearchClear,
    /// The messages search field was submitted.
    MessagesSearchSubmit,
    /// The search scope dropdown changed.
    MessagesSearchScopeSet(usize),
    /// The fetch type dropdown changed.
    MessagesFetchTypeSet(usize),
    /// The live/cached mode toggler changed.
    MessagesToggleMode(bool),
    /// Refresh the cache of the active topic.
    MessagesRefreshCache,
    /// Destroy the cache of the active topic (after confirmation).
    MessagesDestroyCache,
    /// Fetch messages for the active tab.
    MessagesFetch,
    /// Cancel the in-flight messages fetch.
    MessagesStop,
    /// Messages were fetched for a topic.
    MessagesFetched {
        connection_id: isize,
        topic_name: String,
        response: MessagesResponse,
    },
    /// Fetching messages failed.
    MessagesError {
        connection_id: isize,
        topic_name: String,
        message: String,
    },
    /// Navigate to the page typed in the page input.
    MessagesGotoPage,
    /// Go to the previous cached page.
    MessagesPrevPage,
    /// Go to the next cached page.
    MessagesNextPage,
    /// The page input field changed.
    MessagesPageInput(String),
    /// The page size dropdown changed.
    MessagesPageSizeSet(usize),
    /// The max messages spin button changed.
    MessagesMaxMessages(f64),
    /// Refresh the total messages counter (live mode).
    MessagesRefreshTotalCounter,
    /// The total messages counter was counted.
    MessagesTotalCounted {
        connection_id: isize,
        topic_name: String,
        total: isize,
    },
    /// The viewer segmented control changed.
    MessagesViewerMode(segmented_button::Entity),
    /// The viewer search query changed.
    MessagesViewerSearch(String),
    /// Search for the next match of the viewer search query.
    MessagesViewerSearchNext,
    /// Copy the viewer headers to the clipboard.
    MessagesViewerCopyHeaders,
    /// Copy the viewer's selected value, or the whole value when nothing is
    /// selected, to the clipboard.
    MessagesViewerCopyValue,
    /// Copy the recorded context topic name to the clipboard.
    CopyTopicName,
    /// Copy the selected messages to the clipboard in `format`.
    MessagesCopy(CopyFormat),
    /// Resend the selected messages to the broker (with or without keys).
    MessagesResend { with_key: bool },
    /// The resend of the selected messages finished.
    MessagesResent { failed: usize },
    /// Open the send messages dialog for the active topic.
    MessagesOpenSendDialog,
    /// A control message from the send messages dialog.
    SendForm(SendFormMessage),
    /// The partition list of the send dialog topic was fetched.
    SendPartitionsLoaded(Vec<i32>),
    /// The send messages operation finished.
    SendFinished { multiple: bool, failed: usize },
    /// Open the cache settings dialog for the active topic.
    MessagesOpenCacheSettings,
    /// A control message from the cache settings dialog.
    CacheSettingsForm(CacheSettingsFormMessage),
    /// The topic messages/partitions counts were refreshed for the cache
    /// settings dialog.
    CacheSettingsCountLoaded { total: isize, partitions: usize },
    /// Open the cache manager dialog and load its data.
    CacheManagerOpen,
    /// Refresh the cache manager data.
    CacheManagerRefresh,
    /// The cache manager scan finished.
    CacheManagerLoaded(CacheManagerData),
    /// A cache manager row was clicked.
    CacheManagerItemSelect(table::Entity),
    /// A cache manager category header was clicked (sort).
    CacheManagerCategorySelect(CacheCategory),
    /// Delete the selected topic cache.
    CacheManagerDelete,
    /// The consumer threads spin button changed.
    SettingsThreads(f64),
    /// The connection timeout spin button changed.
    SettingsTimeout(f64),
    /// The full timestamp toggler changed.
    SettingsFullTimestamp(bool),
    /// The sort column dropdown changed.
    SettingsSortColumn(usize),
    /// The sort order dropdown changed.
    SettingsSortOrder(usize),
    /// The theme dropdown changed.
    SettingsTheme(usize),
    /// Open the native folder chooser to pick the cache directory.
    SettingsChooseCacheDir,
    /// The folder chooser returned the selected cache directory.
    SettingsCacheDirChosen(Option<String>),
    /// Quit the application.
    Quit,
}

/// Map a persisted [`AppTheme`] preference to a libcosmic theme. Dark and
/// Light pin the brightness while keeping the desktop accent color when
/// cosmic theme data is available; System follows the desktop preference.
///
/// Outside COSMIC there is usually no cosmic theme data, and the
/// `system_dark`/`system_light` helpers then fall back to `Theme::default()`,
/// which is desktop-name dependent (dark on anything but GNOME). Substitute
/// the built-in palette when the result has the wrong brightness so a pinned
/// Dark/Light choice always gets the requested one.
///
/// Pinned themes are wrapped in `ThemeType::Custom` instead of
/// `ThemeType::System`: libcosmic re-applies the system theme to any
/// `System` variant on every theme-config watcher emission, and the
/// file-based watcher (used when no cosmic settings daemon is reachable,
/// e.g. on Windows) emits an initial value on subscribe — dark with an
/// empty cosmic-config store — which would silently revert the pinned
/// choice. `Custom` is ignored by that apply path on every platform.
pub fn theme_for(app_theme: AppTheme) -> cosmic::theme::Theme {
    match app_theme {
        AppTheme::Dark => {
            let theme = cosmic::theme::system_dark();
            let cosmic = if theme.theme_type.is_dark() {
                theme.cosmic().clone()
            } else {
                cosmic::cosmic_theme::Theme::dark_default()
            };
            cosmic::theme::Theme::custom(Arc::new(cosmic))
        }
        AppTheme::Light => {
            let theme = cosmic::theme::system_light();
            let cosmic = if theme.theme_type.is_dark() {
                cosmic::cosmic_theme::Theme::light_default()
            } else {
                theme.cosmic().clone()
            };
            cosmic::theme::Theme::custom(Arc::new(cosmic))
        }
        AppTheme::System => cosmic::theme::system_preference(),
    }
}

/// Create a COSMIC application from the app model
impl cosmic::Application for AppModel {
    /// The async executor that will be used to run your application's commands.
    type Executor = cosmic::executor::Default;

    /// Persisted window state received at startup.
    type Flags = State;

    /// Messages which the application and its widgets will emit.
    type Message = Message;

    /// Unique identifier in RDNN (reverse domain name notation) format.
    const APP_ID: &'static str = "dev.baldi.KRust";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    /// Initializes the application with any given flags and startup commands.
    fn init(core: cosmic::Core, state: Self::Flags) -> (Self, Task<cosmic::Action<Self::Message>>) {
        // Create a nav bar with three page items.
        let mut nav = nav_bar::Model::default();

        nav.insert()
            .text(fl!("page-home"))
            .data::<Page>(Page::Home)
            .icon(icon::from_name("user-home-symbolic"))
            .activate();

        nav.insert()
            .text(fl!("page-topics"))
            .data::<Page>(Page::Topics)
            .icon(icon::from_name("view-list-symbolic"));

        nav.insert()
            .text(fl!("page-messages"))
            .data::<Page>(Page::Messages)
            .icon(icon::from_name("mail-unread-symbolic"));

        // Create the about widget
        let about = About::default()
            .name(fl!("app-title"))
            .icon(widget::icon::from_svg_bytes(APP_ICON))
            .version(env!("CARGO_PKG_VERSION"))
            .links([(fl!("repository"), REPOSITORY)])
            .license(env!("CARGO_PKG_LICENSE"));

        let mut repository = Repository::new();
        let connections = match repository.list_all_connections() {
            Ok(connections) => connections,
            Err(err) => {
                warn!("failed to load connections: {err}");
                Vec::new()
            }
        };

        let settings = Settings::read().unwrap_or_default();

        // Construct the app model with the runtime's core.
        let mut app = AppModel {
            core,
            context_page: ContextPage::default(),
            about,
            nav,
            key_binds: key_bind::key_binds(),
            modifiers: keyboard::Modifiers::empty(),
            connections,
            connection_form: ConnectionForm::new(None),
            connected: Vec::new(),
            topics_tabs: segmented_button::SingleSelectModel::default(),
            topics_states: HashMap::new(),
            messages_tabs: segmented_button::SingleSelectModel::default(),
            messages_states: HashMap::new(),
            create_topic_form: CreateTopicForm::new(),
            create_topic_connection: None,
            send_form: None,
            cache_settings_form: None,
            cache_manager: None,
            settings,
            dialog: None,
            tasks: Vec::new(),
            show_tasks: false,
            status: None,
            context_topic_name: None,
            window_size: (state.width as f32, state.height as f32),
        };

        // Create a startup command that sets the window title.
        let command = app.update_title();

        (app, command)
    }

    /// Elements to pack at the start of the header bar.
    fn header_start(&self) -> Vec<Element<'_, Self::Message>> {
        let menu_bar = menu::bar(vec![menu::Tree::with_children(
            menu::root(fl!("menu")).apply(Element::from),
            menu::items(
                &self.key_binds,
                vec![
                    menu::Item::Button(
                        fl!("add-connection"),
                        Some(icon::from_name("list-add-symbolic").size(16).into()),
                        MenuAction::AddConnection,
                    ),
                    menu::Item::Button(
                        fl!("settings"),
                        Some(
                            icon::from_name("applications-system-symbolic")
                                .size(16)
                                .into(),
                        ),
                        MenuAction::Settings,
                    ),
                    menu::Item::Button(
                        fl!("cache-manager"),
                        Some(icon::from_name("drive-harddisk-symbolic").size(16).into()),
                        MenuAction::CacheManager,
                    ),
                    menu::Item::Divider,
                    menu::Item::Button(
                        fl!("keyboard"),
                        Some(icon::from_name("input-keyboard-symbolic").size(16).into()),
                        MenuAction::Shortcuts,
                    ),
                    menu::Item::Button(
                        fl!("about"),
                        Some(icon::from_name("help-about-symbolic").size(16).into()),
                        MenuAction::About,
                    ),
                    menu::Item::Divider,
                    menu::Item::Button(
                        fl!("quit"),
                        Some(icon::from_name("application-exit-symbolic").size(16).into()),
                        MenuAction::Quit,
                    ),
                ],
            ),
        )]);
        // The default 150px item width ellipsizes labels like
        // "Add connection" together with their shortcut; widen so nothing
        // is cut off.
        let menu_bar = menu_bar.item_width(menu::ItemWidth::Uniform(240));

        vec![menu_bar.into()]
    }

    /// Enables the COSMIC application to create a nav bar with this model.
    fn nav_model(&self) -> Option<&nav_bar::Model> {
        Some(&self.nav)
    }

    /// Display a context drawer if the context page is requested.
    fn context_drawer(&self) -> context_drawer::ContextDrawer<'_, Self::Message> {
        match self.context_page {
            ContextPage::About => widget::context_drawer(
                widget::about(&self.about, |url| Message::LaunchUrl(url.to_string())),
                Message::ToggleContextPage(ContextPage::About),
            ),
        }
    }

    /// Displays a dialog in the center of the application window when `Some`.
    fn dialog(&self) -> Option<Element<'_, Self::Message>> {
        match &self.dialog {
            Some(DialogKind::AddConnection { .. }) => Some(connection_dialog::view(
                &self.connection_form,
                self.window_size.0,
            )),
            Some(DialogKind::CreateTopic) => Some(create_topic_dialog::view(
                &self.create_topic_form,
                self.window_size.0,
            )),
            Some(DialogKind::SendMessages) => self
                .send_form
                .as_ref()
                .map(|form| send_dialog::view(form, self.window_size.0)),
            Some(DialogKind::CacheSettings) => self
                .cache_settings_form
                .as_ref()
                .map(|form| cache_settings_dialog::view(form, self.window_size.0)),
            Some(DialogKind::Settings) => {
                Some(settings_dialog::view(&self.settings, self.window_size.0))
            }
            Some(DialogKind::CacheManager) => self
                .cache_manager
                .as_ref()
                .map(|state| cache_manager_dialog::view(state, self.window_size.0)),
            Some(kind) => Some(crate::ui::dialogs::element(
                kind,
                &self.key_binds,
                self.window_size.0,
            )),
            None => None,
        }
    }

    /// Describes the interface based on the current state of the application model.
    ///
    /// Application events will be processed through the view. Any messages emitted by
    /// events received by widgets will be passed to the update method.
    fn view(&self) -> Element<'_, Self::Message> {
        let content: Element<_> = match self.nav.active_data::<Page>().unwrap() {
            Page::Home => self.view_home(),
            Page::Topics => self.view_topics(),
            Page::Messages => self.view_messages(),
        };

        let mut column = widget::column::with_capacity(2)
            .push(
                widget::row::with_capacity(2)
                    .push(self.view_sidebar())
                    .push(content)
                    .height(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill);

        if let Some(status) = &self.status {
            column = column.push(status_bar::view(status));
        }

        column.into()
    }

    /// Register subscriptions for this application.
    ///
    /// Subscriptions are long-running async tasks running in the background which
    /// emit messages to the application through a channel.
    fn subscription(&self) -> Subscription<Self::Message> {
        // Backend task events, relayed into the message loop.
        let tasks = Subscription::run(|| {
            cosmic::iced::stream::channel(
                64,
                |mut emitter: futures::channel::mpsc::Sender<_>| async move {
                    let mut receiver = TASK_EVENTS.subscribe();
                    loop {
                        match receiver.recv().await {
                            Ok(event) => {
                                if emitter.send(Message::TaskEvent(event)).await.is_err() {
                                    break;
                                }
                            }
                            Err(tokio::sync::broadcast::error::RecvError::Lagged(count)) => {
                                warn!("task event channel lagged, dropped {count} events");
                            }
                            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                        }
                    }
                },
            )
        });

        // Keyboard shortcuts from the menu key binds, plus global modifier
        // tracking so modifier-based row clicks (ctrl/shift selection) can
        // be resolved; clicks themselves carry no modifiers.
        let keys = event::listen_with(|event, status, _window_id| {
            match event {
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key,
                    modifiers,
                    physical_key,
                    ..
                }) => {
                    // Keys a focused widget handles (text inputs capture
                    // them) must not also trigger app shortcuts.
                    match status {
                        event::Status::Captured => return None,
                        event::Status::Ignored => {}
                    }
                    let key_binds = key_bind::key_binds();
                    key_binds
                        .iter()
                        .find(|(key_bind, _)| {
                            key_bind.matches(modifiers, &key, Some(&physical_key))
                        })
                        .map(|(_, action)| action.message())
                }
                Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                    Some(Message::ModifiersChanged(modifiers))
                }
                _ => None,
            }
        });

        Subscription::batch(vec![tasks, keys])
    }

    /// Handles messages emitted by the application and its widgets.
    ///
    /// Tasks may be returned for asynchronous execution of code in the background
    /// on the application's async runtime.
    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::LaunchUrl(url) => match open::that_detached(&url) {
                Ok(()) => {}
                Err(err) => {
                    error!("failed to open {url:?}: {err}");
                }
            },

            Message::ToggleContextPage(context_page) => {
                if self.context_page == context_page {
                    // Toggle visibility of the context drawer when the page is the same.
                    self.toggle_show_context();
                } else {
                    // Open the context drawer to display the requested context page.
                    self.context_page = context_page;
                    self.set_show_context(true);
                }
            }

            Message::TaskEvent(event) => return self.on_task_event(event),

            Message::TaskRemove { id } => {
                self.tasks.retain(|task| task.task.id != id);
                if self.tasks.is_empty() {
                    self.show_tasks = false;
                    // krust keeps the elapsed duration visible after the last task.
                    if let Some(status) = &mut self.status {
                        status.stop_with_info(None, None);
                    }
                }
            }

            Message::TaskCancel { id } => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.task.id == id)
                    && let Some(token) = &task.task.token
                {
                    token.cancel();
                }
                return remove_task_after_linger(id);
            }

            Message::ToggleTasks => {
                self.show_tasks = !self.show_tasks;
            }

            Message::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers;
            }

            Message::StatusHideBanner => {
                if let Some(status) = &mut self.status {
                    status.hide_banner();
                }
            }

            Message::OpenDialog(dialog) => {
                // Initialize the connection form when opening the add/edit dialog.
                if let DialogKind::AddConnection { connection } = &dialog {
                    let current = connection.as_ref().and_then(|id| {
                        self.connections.iter().find(|c| c.id == Some(*id)).cloned()
                    });
                    self.connection_form = ConnectionForm::new(current.as_ref());
                }
                self.dialog = Some(dialog);
            }

            Message::CloseDialog => {
                self.dialog = None;
            }

            Message::ToggleConnection { id, connected } => {
                info!("connection {id} connected: {connected}");
                if connected {
                    if !self.connected.contains(&id) {
                        self.connected.push(id);
                    }
                    self.open_topics_tab(id);
                    let title = self.activate_page(Page::Topics);
                    let refresh = self.refresh_topics(id);
                    return cosmic::task::batch(vec![title, refresh]);
                }
                self.connected.retain(|&x| x != id);
                self.close_connection_tabs(id);
            }

            Message::ConnectionForm(message) => return self.on_connection_form(message),

            Message::ConfirmAction(ConfirmAction::DeleteConnection(id)) => {
                let mut repository = Repository::new();
                match repository.delete_connection(id) {
                    Ok(_) => {
                        self.connections.retain(|c| c.id != Some(id));
                        self.connected.retain(|&x| x != id);
                        self.close_connection_tabs(id);
                        self.dialog = None;
                    }
                    Err(err) => {
                        error!("failed to delete connection {id}: {err}");
                        self.dialog = Some(DialogKind::Error(err.to_string()));
                    }
                }
            }

            Message::ConfirmAction(ConfirmAction::DeleteTopic {
                connection_id,
                name,
            }) => {
                self.dialog = None;
                return self.delete_topic(connection_id, name);
            }

            Message::TopicsTabActivate(entity) => {
                self.topics_tabs.activate(entity);
            }

            Message::TopicsItemSelect(entity) => {
                if let Some(state) = self.active_topics_state_mut() {
                    state.table.activate(entity);
                }
            }

            Message::TopicsOpenTopic(entity) => {
                // Open the messages tab for the double-clicked topic.
                let topic_name = self
                    .active_topics_state()
                    .and_then(|state| state.table.item(entity))
                    .map(|row| row.name.clone());
                if let (Some(connection_id), Some(topic_name)) =
                    (self.active_topics_connection(), topic_name)
                {
                    return self.open_messages_tab(connection_id, topic_name);
                }
            }

            Message::TopicsItemRightClick(entity) => {
                let name = self
                    .active_topics_state()
                    .and_then(|state| state.table.item(entity))
                    .map(|row| row.name.clone());
                self.context_topic_name = name;
            }

            Message::TopicsCategorySelect(category) => {
                if let Some(state) = self.active_topics_state_mut() {
                    let mut ascending = true;
                    if let Some((old_category, old_ascending)) = state.sort
                        && old_category == category
                    {
                        ascending = !old_ascending;
                    }
                    state.sort = Some((category, ascending));
                    state.table.sort(category, ascending);
                }
            }

            Message::TopicsSearch(query) => {
                if let Some(state) = self.active_topics_state_mut() {
                    state.search = query;
                    state.rebuild();
                }
            }

            Message::TopicsToggleFavouritesFilter(enabled) => {
                if let Some(state) = self.active_topics_state_mut() {
                    state.favourites_only = enabled;
                    state.rebuild();
                }
            }

            Message::TopicsToggleFavourite => {
                let selection = self
                    .active_topics_state()
                    .and_then(|state| state.selected())
                    .map(str::to_string);
                if let (Some(connection_id), Some(name)) =
                    (self.active_topics_connection(), selection)
                {
                    self.toggle_favourite(connection_id, &name);
                }
            }

            Message::TopicsCreateTopic => {
                if let Some(connection_id) = self.active_topics_connection() {
                    self.create_topic_form = CreateTopicForm::new();
                    self.create_topic_connection = Some(connection_id);
                    self.dialog = Some(DialogKind::CreateTopic);
                }
            }

            Message::CreateTopicForm(message) => return self.on_create_topic_form(message),

            Message::TopicsDeleteTopic => {
                let selection = self
                    .active_topics_state()
                    .and_then(|state| state.selected())
                    .map(str::to_string);
                if let (Some(connection_id), Some(name)) =
                    (self.active_topics_connection(), selection)
                {
                    self.dialog = Some(DialogKind::Confirm {
                        title: fl!("delete"),
                        body: fl!("confirm-delete-topic"),
                        action: ConfirmAction::DeleteTopic {
                            connection_id,
                            name,
                        },
                    });
                }
            }

            Message::TopicsRefresh => {
                if let Some(connection_id) = self.active_topics_connection() {
                    return self.refresh_topics(connection_id);
                }
            }

            Message::TopicsListed {
                connection_id,
                topics,
            } => {
                return self.on_topics_listed(connection_id, topics);
            }

            Message::TopicsError {
                connection_id,
                message,
                disconnect,
            } => {
                let hide = self.status_stop(
                    Some(format!("{}: {message}", fl!("problem-listing-topics"))),
                    Some(status_bar::StatusBarMode::Error),
                );
                self.dialog = Some(DialogKind::Error(message));
                if disconnect {
                    self.close_connection_tabs(connection_id);
                    self.connected.retain(|&x| x != connection_id);
                }
                return hide;
            }

            Message::TopicCreated {
                connection_id,
                error,
            } => match error {
                None => {
                    self.dialog = None;
                    self.status_show(
                        Some(fl!("topic-created")),
                        Some(status_bar::StatusBarMode::Info),
                    );
                    return self.refresh_topics(connection_id);
                }
                Some(message) => {
                    self.dialog = Some(DialogKind::Error(message));
                }
            },

            Message::TopicDeleted { connection_id } => {
                return self.refresh_topics(connection_id);
            }

            Message::TopicError { message } => {
                self.dialog = Some(DialogKind::Error(message));
            }

            Message::MessagesTabActivate(entity) => {
                self.messages_tabs.activate(entity);
                // The list keeps its tree state across tab switches (iced
                // matches list widgets by type only); rebuild the newly
                // active tab's content so the list recomputes instead of
                // indexing stale offsets from the previous tab.
                self.refresh_active_messages();
            }

            Message::MessagesTabClose(entity) => {
                if let Some(key) = self.messages_tabs.data::<MessagesTabKey>(entity) {
                    let key = (key.connection_id, key.topic_name.clone());
                    self.close_messages_tab(key);
                }
            }

            Message::MessagesTabContext(entity) => {
                let name = self
                    .messages_tabs
                    .data::<MessagesTabKey>(entity)
                    .map(|key| key.topic_name.clone());
                self.context_topic_name = name;
            }

            Message::Surface(action) => {
                // Re-publish for the cosmic runtime, which creates or destroys
                // the native popup surface (cosmic-files pattern).
                return cosmic::task::message(cosmic::Action::Surface(action));
            }

            Message::MessagesRowSelect(index) => {
                // Row clicks carry no modifiers; resolve them from the
                // globally tracked keyboard state (cosmic-files pattern).
                let ctrl = self.modifiers.control();
                let shift = self.modifiers.shift();
                if let Some(state) = self.active_messages_state_mut() {
                    if shift {
                        // Range from the anchor to the clicked row. The anchor
                        // survives, so repeated shift-clicks keep extending
                        // from the original row.
                        match state.select_anchor {
                            Some(anchor) => {
                                let (start, end) = (anchor.min(index), anchor.max(index));
                                state.selected = (start..=end).collect();
                            }
                            None => {
                                state.selected = vec![index];
                                state.select_anchor = Some(index);
                            }
                        }
                    } else if ctrl {
                        // Toggle the row, keep the rest of the selection.
                        if let Some(position) = state.selected.iter().position(|&i| i == index) {
                            state.selected.remove(position);
                        } else {
                            state.selected.push(index);
                        }
                        state.select_anchor = Some(index);
                    } else {
                        // Plain click: only this row.
                        state.selected = vec![index];
                        state.select_anchor = Some(index);
                    }
                    // The clicked row shows in the viewer while it stays
                    // selected.
                    if state.selected.contains(&index) {
                        state.viewer = state.list_content.get(index).cloned();
                        if let Some(row) = state.viewer.as_ref() {
                            text_box::set_content(&state.viewer_editor, &row.message.value);
                        }
                    } else {
                        state.viewer = None;
                    }
                }
            }

            Message::MessagesSelectAll => {
                if let Some(state) = self.active_messages_state_mut() {
                    state.selected = (0..state.list_content.len()).collect();
                }
            }

            Message::MessagesCategorySelect(category) => {
                // Compute the cached flag before the mutable borrow.
                let cached = self
                    .active_messages_state()
                    .map(|state| !matches!(state.mode, MessagesMode::Live))
                    .unwrap_or(false);

                if let Some(state) = self.active_messages_state_mut() {
                    let mut ascending = true;
                    if let Some((old_category, old_ascending)) = state.sort
                        && old_category == category
                    {
                        ascending = !old_ascending;
                    }
                    state.sort = Some((category, ascending));
                    if cached {
                        // Cached pages are sorted by the server.
                        return self.fetch_messages();
                    }
                    state.rebuild();
                }
            }

            Message::MessagesScrollHeader(viewport) => {
                // Keep the body horizontally aligned with the fixed header.
                if let Some(state) = self.active_messages_state() {
                    return scroll_to(
                        state.scroll_table_id.clone(),
                        AbsoluteOffset {
                            x: Some(viewport.absolute_offset().x),
                            y: None,
                        },
                    );
                }
            }
            Message::MessagesScrollTable(viewport) => {
                // Keep the header horizontally aligned with the body.
                if let Some(state) = self.active_messages_state() {
                    return scroll_to(
                        state.scroll_header_id.clone(),
                        AbsoluteOffset {
                            x: Some(viewport.absolute_offset().x),
                            y: None,
                        },
                    );
                }
            }

            Message::MessagesSearch(query) => {
                if let Some(state) = self.active_messages_state_mut() {
                    state.search = query;
                    // Live search is applied client-side per keystroke.
                    state.rebuild();
                }
            }

            Message::MessagesSearchClear => {
                let cached = self
                    .active_messages_state()
                    .map(|state| !matches!(state.mode, MessagesMode::Live))
                    .unwrap_or(false);
                if let Some(state) = self.active_messages_state_mut() {
                    state.search.clear();
                    // Live search is applied client-side per keystroke.
                    state.rebuild();
                }
                if cached {
                    // Cached search is applied server-side on submit; redo the
                    // fetch with the now-empty query.
                    return self.fetch_messages();
                }
            }

            Message::MessagesSearchSubmit => {
                // Cached search is applied server-side on submit.
                let cached = self
                    .active_messages_state()
                    .map(|state| !matches!(state.mode, MessagesMode::Live))
                    .unwrap_or(false);
                if cached {
                    return self.fetch_messages();
                }
            }

            Message::MessagesSearchScopeSet(index) => {
                if let Some(scope) = SearchScope::VALUES.get(index).copied()
                    && let Some(state) = self.active_messages_state_mut()
                {
                    state.search_scope = scope;
                    state.rebuild();
                }
            }

            Message::MessagesFetchTypeSet(index) => {
                if let Some(fetch) = KafkaFetch::VALUES.get(index).copied()
                    && let Some(state) = self.active_messages_state_mut()
                {
                    state.fetch_type = fetch;
                }
            }

            Message::MessagesToggleMode(enabled) => {
                if let Some(state) = self.active_messages_state_mut() {
                    state.mode = if enabled {
                        MessagesMode::Cached { refresh: false }
                    } else {
                        MessagesMode::Live
                    };
                    // Mode switches do not refetch; the user presses fetch.
                }
            }

            Message::MessagesRefreshCache => {
                if let Some(state) = self.active_messages_state_mut() {
                    state.mode = MessagesMode::Cached { refresh: true };
                    // The fetch destroys and rebuilds the cache: clear the
                    // table now so stale rows do not linger while it runs.
                    state.clear_table();
                }
                return self.fetch_messages();
            }

            Message::MessagesDestroyCache => {
                if let Some((connection_id, topic_name)) = self.active_messages_key() {
                    self.dialog = Some(DialogKind::Confirm {
                        title: fl!("destroy-cache"),
                        body: fl!("confirm-destroy-cache"),
                        action: ConfirmAction::DestroyCache {
                            connection_id,
                            topic_name,
                        },
                    });
                }
            }

            Message::ConfirmAction(ConfirmAction::DestroyCache {
                connection_id,
                topic_name,
            }) => {
                self.dialog = None;
                // Synchronous cleanup of the topic's cached messages.
                let topic = MessagesWorker::new().cleanup_messages(&MessagesCleanupRequest {
                    connection_id,
                    topic_name: topic_name.clone(),
                    refresh: false,
                });
                if let Some(state) = self.messages_states.get_mut(&(connection_id, topic_name)) {
                    state.mode = MessagesMode::Live;
                    state.cache_settings = None;
                    state.topic.cached = None;
                    if let Some(topic) = topic {
                        state.topic = topic;
                    }
                }
                return self.status_stop(Some(fl!("cache-destroyed")), None);
            }

            Message::MessagesFetch => {
                // Clear the table right away: the fetch replaces the rows,
                // and stale messages must not linger while the new ones are
                // in flight.
                if let Some(state) = self.active_messages_state_mut() {
                    state.clear_table();
                }
                return self.fetch_messages();
            }

            Message::MessagesStop => {
                if let Some(state) = self.active_messages_state_mut() {
                    state.token.cancel();
                }
                return self.status_stop(Some(fl!("operation-cancelled")), None);
            }

            Message::MessagesFetched {
                connection_id,
                topic_name,
                response,
            } => {
                let Some(state) = self
                    .messages_states
                    .get_mut(&(connection_id, topic_name.clone()))
                else {
                    return Task::none();
                };
                // The fetch (and any cache build) is done; its connection is
                // closed, so the Show-messages button can be re-enabled.
                state.fetching = false;
                // A cancelled fetch returns an empty response; keep the rows.
                if state.token.is_cancelled() {
                    return Task::none();
                }
                if let Some(topic) = response.topic.clone() {
                    state.topic = topic;
                    state.cache_settings = state.topic.cached.clone();
                }
                state.timestamp_formatter = self.settings.timestamp_formatter();
                state.rows = response
                    .messages
                    .into_iter()
                    .map(|message| MessageRow::new(message, &state.timestamp_formatter))
                    .collect();
                state.total = response.total;
                state.page_input = state.page.to_string();
                state.viewer = None;
                state.rebuild();

                let count = state.rows.len();
                return self.status_stop(Some(format!("{count} {}", fl!("messages-loaded"))), None);
            }

            Message::MessagesError {
                connection_id,
                topic_name,
                message,
            } => {
                // A failed fetch is done; its connection is closed.
                if let Some(state) = self.messages_states.get_mut(&(connection_id, topic_name)) {
                    state.fetching = false;
                }
                return self.status_stop(Some(message), Some(status_bar::StatusBarMode::Error));
            }

            Message::MessagesGotoPage => {
                let Some(key) = self.active_messages_key() else {
                    return Task::none();
                };
                let Some(state) = self.messages_states.get_mut(&key) else {
                    return Task::none();
                };
                let last = messages::last_page(state).max(1);
                if let Ok(page) = state.page_input.parse::<isize>() {
                    state.page = page.clamp(1, last) as usize;
                    state.page_input = state.page.to_string();
                }
                return self.fetch_messages();
            }

            Message::MessagesPrevPage => return self.messages_page_delta(-1),

            Message::MessagesNextPage => return self.messages_page_delta(1),

            Message::MessagesPageInput(value) => {
                if let Some(state) = self.active_messages_state_mut() {
                    state.page_input = value;
                }
            }

            Message::MessagesPageSizeSet(index) => {
                if let Some(size) = AVAILABLE_PAGE_SIZES.get(index).copied() {
                    let cached = self
                        .active_messages_state()
                        .map(|state| !matches!(state.mode, MessagesMode::Live))
                        .unwrap_or(false);
                    if let Some(state) = self.active_messages_state_mut() {
                        state.page_size = size;
                        state.page = 1;
                        state.page_input = "1".to_string();
                        state.rebuild();
                    }
                    if cached {
                        return self.fetch_messages();
                    }
                }
            }

            Message::MessagesMaxMessages(value) => {
                if let Some(state) = self.active_messages_state_mut() {
                    state.max_messages = value;
                }
            }

            Message::MessagesRefreshTotalCounter => return self.refresh_total_counter(),

            Message::MessagesTotalCounted {
                connection_id,
                topic_name,
                total,
            } => {
                if let Some(state) = self.messages_states.get_mut(&(connection_id, topic_name)) {
                    state.total_counter = Some(total);
                }
                return self.status_stop(None, None);
            }

            Message::MessagesViewerMode(entity) => {
                if let Some(state) = self.active_messages_state_mut() {
                    state.viewer_tabs.activate(entity);
                }
            }

            Message::MessagesViewerSearch(query) => {
                if let Some(state) = self.active_messages_state_mut() {
                    state.viewer_search = query;
                    if state.viewer_search.is_empty() {
                        // Nothing left to search: drop the stale match
                        // highlight (search_next ignores empty queries).
                        message_viewer::clear_highlight(&state.viewer_editor);
                    }
                }
            }

            Message::MessagesViewerSearchNext => {
                if let Some(state) = self.active_messages_state() {
                    message_viewer::search_next(&state.viewer_editor, &state.viewer_search);
                }
            }

            Message::MessagesViewerCopyHeaders => {
                let text = self
                    .active_messages_state()
                    .and_then(|state| state.viewer.as_ref())
                    .map(|row| {
                        row.message
                            .headers
                            .iter()
                            .map(|header| {
                                format!("{}: {}", header.key, header.value.as_deref().unwrap_or(""))
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    });
                if let Some(text) = text.filter(|text| !text.is_empty()) {
                    return Task::batch([
                        self.status_stop(Some(fl!("copied")), None),
                        cosmic::iced::clipboard::write(text),
                    ]);
                }
            }

            Message::MessagesViewerCopyValue => {
                let Some(state) = self.active_messages_state() else {
                    return Task::none();
                };
                let text = {
                    let editor = state.viewer_editor.lock().unwrap();
                    editor
                        .copy_selection()
                        .filter(|selection| !selection.is_empty())
                        .unwrap_or_else(|| {
                            editor.with_buffer(|buffer| {
                                buffer
                                    .lines
                                    .iter()
                                    .map(|line| line.text())
                                    .collect::<Vec<_>>()
                                    .join("\n")
                            })
                        })
                };
                if text.is_empty() {
                    return Task::none();
                }
                return Task::batch([
                    self.status_stop(Some(fl!("copied")), None),
                    cosmic::iced::clipboard::write(text),
                ]);
            }

            Message::CopyTopicName => {
                let Some(name) = self.context_topic_name.clone() else {
                    return Task::none();
                };
                return Task::batch([
                    self.status_stop(Some(fl!("copied")), None),
                    cosmic::iced::clipboard::write(name),
                ]);
            }

            Message::MessagesCopy(format) => {
                let Some(state) = self.active_messages_state() else {
                    return Task::none();
                };
                let selected: Vec<KrustMessage> = state
                    .selected_rows()
                    .into_iter()
                    .map(|row| row.message)
                    .collect();
                if selected.is_empty() {
                    return Task::none();
                }
                let timestamp_formatter = self.settings.timestamp_formatter();
                let data = match format {
                    CopyFormat::AllAsCsv => {
                        messages::copy_all_as_csv(&selected, &timestamp_formatter)
                    }
                    CopyFormat::KeyValue => messages::copy_key_value(&selected),
                    CopyFormat::Value => messages::copy_value(&selected),
                    CopyFormat::Key => messages::copy_key(&selected),
                };
                return Task::batch([
                    self.status_stop(Some(fl!("copied")), None),
                    cosmic::iced::clipboard::write(data),
                ]);
            }

            Message::MessagesResend { with_key } => {
                let Some(state) = self.active_messages_state() else {
                    return Task::none();
                };
                let topic_name = state.topic_name.clone();
                let connection = state.connection.clone();
                let mut messages: Vec<KrustMessage> = state
                    .selected_rows()
                    .into_iter()
                    .map(|row| {
                        let mut message = row.message;
                        if !with_key {
                            message.key = None;
                        }
                        message
                    })
                    .collect();
                if messages.is_empty() {
                    return Task::none();
                }
                messages.sort_by(|a, b| {
                    a.timestamp
                        .partial_cmp(&b.timestamp)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });

                let task =
                    BackendTask::new(TaskVariant::SendMessages, Some(topic_name.clone()), None);
                emit_task(TaskEvent::AddTask(task.clone()));
                self.status_show(Some(fl!("resending")), None);

                return cosmic::task::future(async move {
                    let failed = KafkaBackend::new(&connection)
                        .send_messages(&topic_name, &messages, Some(task))
                        .await;
                    Message::MessagesResent { failed }
                });
            }

            Message::MessagesResent { failed } => {
                if failed > 0 {
                    return self.status_stop(
                        Some(fl!("send-failed", count = (failed as i64))),
                        Some(status_bar::StatusBarMode::Error),
                    );
                }
                return self.status_stop(Some(fl!("messages-resent")), None);
            }

            Message::MessagesOpenSendDialog => {
                let Some(state) = self.active_messages_state() else {
                    return Task::none();
                };
                let connection = state.connection.clone();
                let topic_name = state.topic_name.clone();
                self.send_form = Some(SendForm::new(connection.clone(), topic_name.clone()));
                self.dialog = Some(DialogKind::SendMessages);

                return cosmic::task::future(async move {
                    let kafka = KafkaBackend::new(&connection);
                    let partitions = kafka.fetch_partitions(&topic_name).await;
                    Message::SendPartitionsLoaded(partitions.iter().map(|p| p.id).collect())
                });
            }

            Message::SendForm(message) => return self.on_send_form(message),

            Message::SendPartitionsLoaded(ids) => {
                if let Some(form) = &mut self.send_form {
                    form.set_partitions(ids);
                }
            }

            Message::SendFinished { multiple, failed } => {
                if failed > 0 {
                    return self.status_stop(
                        Some(fl!("send-failed", count = (failed as i64))),
                        Some(status_bar::StatusBarMode::Error),
                    );
                }
                let text = if multiple {
                    fl!("messages-sent")
                } else {
                    fl!("message-sent")
                };
                return self.status_stop(Some(text), None);
            }

            Message::MessagesOpenCacheSettings => {
                let Some(state) = self.active_messages_state() else {
                    return Task::none();
                };
                let connection = state.connection.clone();
                let topic = state.topic.clone();
                let topic_name = topic.name.clone();
                self.cache_settings_form = Some(CacheSettingsForm::new(connection.clone(), topic));
                self.dialog = Some(DialogKind::CacheSettings);

                return cosmic::task::future(async move {
                    let kafka = KafkaBackend::new(&connection);
                    let topic = kafka
                        .topic_message_count(&topic_name, Some(KafkaFetch::Oldest), None, None)
                        .await;
                    Message::CacheSettingsCountLoaded {
                        total: topic.total.unwrap_or(0),
                        partitions: topic.partitions.len(),
                    }
                });
            }

            Message::CacheSettingsForm(message) => return self.on_cache_settings_form(message),

            Message::CacheSettingsCountLoaded { total, partitions } => {
                if let Some(form) = self.cache_settings_form.as_mut() {
                    form.status_count = Some(total);
                    form.status_partitions = Some(partitions);
                }
            }
            Message::CacheManagerOpen => {
                self.cache_manager = Some(CacheManagerState::new());
                self.dialog = Some(DialogKind::CacheManager);
                let cache_dir = self.settings.cache_dir.clone();
                return cosmic::task::future(async move {
                    Message::CacheManagerLoaded(cache_manager_dialog::load(&cache_dir))
                });
            }
            Message::CacheManagerRefresh => {
                let cache_dir = self.settings.cache_dir.clone();
                return cosmic::task::future(async move {
                    Message::CacheManagerLoaded(cache_manager_dialog::load(&cache_dir))
                });
            }
            Message::CacheManagerLoaded(data) => {
                let mut state = CacheManagerState::new();
                state.disk_total = data.disk_total;
                state.disk_used = data.disk_used;
                state.cache_size = data.cache_size;
                for row in data.rows {
                    let _ = state.table.insert(row);
                }
                // Default sort: biggest cache first.
                state.sort = Some((CacheCategory::DiskUsage, false));
                state.table.sort(CacheCategory::DiskUsage, false);
                self.cache_manager = Some(state);
            }
            Message::CacheManagerItemSelect(entity) => {
                if let Some(state) = self.cache_manager.as_mut() {
                    state.table.activate(entity);
                }
            }
            Message::CacheManagerCategorySelect(category) => {
                if let Some(state) = self.cache_manager.as_mut() {
                    let mut ascending = true;
                    if let Some((old_category, old_ascending)) = state.sort
                        && old_category == category
                    {
                        ascending = !old_ascending;
                    }
                    state.sort = Some((category, ascending));
                    state.table.sort(category, ascending);
                }
            }
            Message::CacheManagerDelete => {
                let selection = self
                    .cache_manager
                    .as_ref()
                    .and_then(|state| state.table.item(state.table.active()))
                    .map(|row| (row.connection_id, row.topic_name.clone()));
                if let Some((connection_id, topic_name)) = selection {
                    let request = MessagesCleanupRequest {
                        connection_id,
                        topic_name,
                        refresh: true,
                    };
                    MessagesWorker::new().cleanup_messages(&request);
                    let cache_dir = self.settings.cache_dir.clone();
                    return cosmic::task::future(async move {
                        Message::CacheManagerLoaded(cache_manager_dialog::load(&cache_dir))
                    });
                }
            }
            Message::SettingsThreads(value) => {
                self.settings.threads_number = value as u8;
                let _ = self.settings.write();
            }
            Message::SettingsTimeout(value) => {
                self.settings.default_connection_timeout = value as usize;
                let _ = self.settings.write();
            }
            Message::SettingsFullTimestamp(value) => {
                self.settings.is_full_timestamp = value;
                let _ = self.settings.write();
            }
            Message::SettingsSortColumn(index) => {
                if let Some(column) = MESSAGE_COLUMNS.get(index) {
                    self.settings.messages_sort_column = column.to_string();
                    let _ = self.settings.write();
                }
            }
            Message::SettingsSortOrder(index) => {
                if let Some(order) = MessagesSortOrder::VALUES.get(index) {
                    self.settings.messages_sort_column_order = order.to_string();
                    let _ = self.settings.write();
                }
            }
            Message::SettingsTheme(index) => {
                self.settings.theme = match index {
                    1 => AppTheme::Dark,
                    2 => AppTheme::Light,
                    _ => AppTheme::System,
                };
                let _ = self.settings.write();
                return cosmic::command::set_theme(theme_for(self.settings.theme));
            }
            Message::SettingsChooseCacheDir => {
                return cosmic::task::future(async move {
                    let result = cosmic::dialog::file_chooser::open::Dialog::new()
                        .title(fl!("choose-folder"))
                        .open_folder()
                        .await;
                    let path = result.ok().and_then(|response| {
                        response
                            .url()
                            .to_file_path()
                            .ok()
                            .map(|path| path.to_string_lossy().to_string())
                    });
                    Message::SettingsCacheDirChosen(path)
                });
            }
            Message::SettingsCacheDirChosen(Some(path)) => {
                self.settings.cache_dir = path;
                let _ = self.settings.write();
            }
            Message::SettingsCacheDirChosen(None) => {}

            Message::Quit => {
                if let Some(id) = self.core.main_window_id() {
                    return window::close(id);
                }
            }
        }
        Task::none()
    }

    /// Called when a nav item is selected.
    fn on_nav_select(&mut self, id: nav_bar::Id) -> Task<cosmic::Action<Self::Message>> {
        // Activate the page in the model.
        self.nav.activate(id);

        // Switching to the messages page remounts the list with a fresh tree
        // state; rebuild the active tab's content so it recomputes from
        // scratch instead of against stale offsets (refresh_active_messages).
        if self.nav.active_data::<Page>() == Some(&Page::Messages) {
            self.refresh_active_messages();
        }

        self.update_title()
    }

    /// Persist the window state on exit.
    fn on_app_exit(&mut self) -> Option<Self::Message> {
        let state = State {
            width: self.window_size.0 as i32,
            height: self.window_size.1 as i32,
            is_maximized: self.core.window.is_maximized,
        };
        if let Err(err) = state.write() {
            warn!("failed to persist window state: {err}");
        }
        None
    }

    /// Track the window size for persistence on exit.
    fn on_window_resize(&mut self, _id: window::Id, width: f32, height: f32) {
        self.window_size = (width, height);
    }
}

impl AppModel {
    /// Handle messages from the connection dialog's controls.
    fn on_connection_form(&mut self, msg: ConnectionFormMessage) -> Task<cosmic::Action<Message>> {
        match msg {
            ConnectionFormMessage::Name(value) => self.connection_form.name = value,
            ConnectionFormMessage::Brokers(value) => self.connection_form.brokers_list = value,
            ConnectionFormMessage::SecurityType(idx) => {
                if let Some(security_type) = KrustConnectionSecurityType::VALUES.get(idx) {
                    self.connection_form.security_type = security_type.clone();
                }
            }
            ConnectionFormMessage::SaslMechanism(value) => {
                self.connection_form.sasl_mechanism = value
            }
            ConnectionFormMessage::SaslUsername(value) => {
                self.connection_form.sasl_username = value
            }
            ConnectionFormMessage::SaslPassword(value) => {
                self.connection_form.sasl_password = value
            }
            ConnectionFormMessage::ToggleSaslPasswordVisible => {
                self.connection_form.sasl_password_hidden =
                    !self.connection_form.sasl_password_hidden
            }
            ConnectionFormMessage::Timeout(value) => self.connection_form.timeout = value,
            ConnectionFormMessage::Color(update) => {
                return self
                    .connection_form
                    .color_picker
                    .update(update)
                    .map(cosmic::Action::App);
            }
            ConnectionFormMessage::Save => {
                let konn = self.connection_form.connection();
                let mut repository = Repository::new();
                match repository.save_connection(&konn) {
                    Ok(saved) => {
                        match self.connections.iter().position(|c| c.id == saved.id) {
                            Some(idx) => self.connections[idx] = saved,
                            None => self.connections.push(saved),
                        }
                        self.dialog = None;
                    }
                    Err(err) => {
                        error!("failed to save connection: {err}");
                        self.dialog = Some(DialogKind::Error(err.to_string()));
                    }
                }
            }
        }
        Task::none()
    }

    /// Updates the header and window titles.
    pub fn update_title(&mut self) -> Task<cosmic::Action<Message>> {
        let mut window_title = fl!("app-title");

        if let Some(page) = self.nav.text(self.nav.active()) {
            window_title.push_str(" — ");
            window_title.push_str(page);
        }

        if let Some(id) = self.core.main_window_id() {
            self.set_window_title(window_title, id)
        } else {
            Task::none()
        }
    }

    /// Sidebar with the connections list and the background task manager.
    fn view_sidebar(&self) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();

        let header = widget::row::with_capacity(2)
            .spacing(spacing.space_s)
            .align_y(Alignment::Center)
            .push(widget::text::title3(fl!("connections")).width(Length::Fill))
            .push(
                widget::button::icon(icon::from_name("list-add-symbolic").size(16)).on_press(
                    Message::OpenDialog(DialogKind::AddConnection { connection: None }),
                ),
            );

        let connections_list = connections::view(&self.connections, &self.connected);

        widget::column::with_capacity(4)
            .spacing(spacing.space_s)
            .padding(spacing.space_s)
            .push(header)
            .push(widget::divider::horizontal::light())
            .push(widget::scrollable(connections_list).height(Length::Fill))
            .push(task_manager::view(&self.tasks, self.show_tasks))
            .width(Length::Fixed(280.0))
            .height(Length::Fill)
            .into()
    }

    /// Handle a backend task event following krust's task manager protocol.
    fn on_task_event(&mut self, event: TaskEvent) -> Task<cosmic::Action<Message>> {
        match event {
            TaskEvent::AddTask(task) => {
                self.tasks.push(task_manager::TaskState::new(task));
                self.show_tasks = true;
                match &mut self.status {
                    Some(status) => status.start(),
                    None => {
                        let mut status = status_bar::State::new();
                        status.start();
                        self.status = Some(status);
                    }
                }
                Task::none()
            }
            TaskEvent::Progress { id, fraction } => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.task.id == id) {
                    task.fraction = fraction;
                    if fraction >= 1.0 && !task.done {
                        task.done = true;
                        return remove_task_after_linger(id);
                    }
                }
                Task::none()
            }
            TaskEvent::RemoveTask { id } => remove_task_after_linger(id),
            TaskEvent::RefreshTopicTab {
                connection_id,
                topic_name,
            } => {
                self.refresh_messages_tab(connection_id, topic_name);
                Task::none()
            }
        }
    }

    /// Home page: the application icon, name, and version.
    fn view_home(&self) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();

        widget::column::with_capacity(4)
            .spacing(spacing.space_s)
            .padding(spacing.space_l)
            .align_x(Alignment::Center)
            .push(widget::icon::icon(widget::icon::from_svg_bytes(APP_ICON)).size(128))
            .push(widget::text::title1(fl!("app-title")))
            .push(widget::text(fl!("welcome")))
            .push(widget::text(format!("v{}", env!("CARGO_PKG_VERSION"))))
            .height(Length::Fill)
            .width(Length::Fill)
            .into()
    }

    /// Topics page: a tab bar (one tab per connected connection) plus the
    /// active tab's topics table and toolbar.
    fn view_topics(&self) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();

        // No topics tab active: prompt the user to connect first.
        let Some(connection_id) = self.active_topics_connection() else {
            return widget::column::with_capacity(2)
                .spacing(spacing.space_s)
                .padding(spacing.space_l)
                .push(widget::text::title3(fl!("page-topics")))
                .push(widget::text(fl!("connect-a-connection")))
                .height(Length::Fill)
                .into();
        };

        let Some(state) = self.topics_states.get(&connection_id) else {
            return widget::text(fl!("page-topics")).into();
        };

        let mut tab_bar =
            widget::tab_bar::horizontal(&self.topics_tabs).on_activate(Message::TopicsTabActivate);
        // A stable, distinct id keeps iced from position-matching this tab
        // bar's tree state with the messages page's tab bar (same tree
        // position, different model). Sharing one state across two models
        // desynchronizes libcosmic's version-keyed paragraph/text-hash maps
        // — slotmap silently drops entities whose version is older than the
        // slot's — and its draw then panics with "invalid SecondaryMap key
        // used" once the versions diverge (e.g. after a tab is closed and
        // reopened, bumping its slot version).
        tab_bar.set_id(widget::Id::new("krust-topics-tab-bar"));

        widget::column::with_capacity(2)
            .push(tab_bar)
            .push(topics::view(state))
            .height(Length::Fill)
            .into()
    }

    /// Messages page: a tab bar (one tab per open topic) plus the active
    /// tab's messages table, viewer, toolbar, and pagination.
    fn view_messages(&self) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();

        // No messages tab active: prompt the user to open a topic first.
        let Some(key) = self.active_messages_key() else {
            return widget::column::with_capacity(2)
                .spacing(spacing.space_s)
                .padding(spacing.space_l)
                .push(widget::text::title3(fl!("page-messages")))
                .push(widget::text(fl!("connect-a-connection")))
                .height(Length::Fill)
                .into();
        };

        let Some(state) = self.messages_states.get(&key) else {
            return widget::text(fl!("page-messages")).into();
        };

        let mut tab_bar = widget::tab_bar::horizontal(&self.messages_tabs)
            .on_activate(Message::MessagesTabActivate)
            .on_close(Message::MessagesTabClose)
            .on_context(Message::MessagesTabContext)
            // One identical per-tab submenu: segmented_button's in-app draw
            // indexes the menu children by tab position (one child per
            // entity), and identity comes from the on_context message.
            .context_menu(Some(menu::nav_context(
                &std::collections::HashMap::new(),
                self.messages_tabs
                    .iter()
                    .map(|_| {
                        vec![menu::Item::Button(
                            fl!("copy-topic-name"),
                            None,
                            MenuAction::CopyTopicName,
                        )]
                    })
                    .collect::<Vec<_>>(),
            )))
            // Native Wayland popups position under the cursor; without this
            // wiring the menu draws via segmented_button's in-app overlay,
            // which misplaces it (the framework's nav_bar() wires the same).
            .window_id_maybe(self.core.main_window_id())
            .on_surface_action(Message::Surface);
        // See view_topics: a distinct id prevents sharing tree state (and
        // its version-keyed maps) with the topics page's tab bar.
        tab_bar.set_id(widget::Id::new("krust-messages-tab-bar"));

        widget::column::with_capacity(2)
            .push(tab_bar)
            .push(messages::view(state))
            .height(Length::Fill)
            .into()
    }

    /// The connection id of the active topics tab, if any.
    fn active_topics_connection(&self) -> Option<isize> {
        self.topics_tabs.active_data::<isize>().copied()
    }

    /// The topics state of the active tab, if any.
    fn active_topics_state(&self) -> Option<&TopicsTabState> {
        let id = self.topics_tabs.active_data::<isize>().copied()?;
        self.topics_states.get(&id)
    }

    /// Mutable topics state of the active tab, if any.
    fn active_topics_state_mut(&mut self) -> Option<&mut TopicsTabState> {
        let id = self.topics_tabs.active_data::<isize>().copied()?;
        self.topics_states.get_mut(&id)
    }

    /// Open (or activate) the topics tab for a connection.
    fn open_topics_tab(&mut self, id: isize) {
        // Activate the existing tab, if present.
        let existing = self
            .topics_tabs
            .iter()
            .find(|entity| self.topics_tabs.data::<isize>(*entity) == Some(&id));
        if let Some(entity) = existing {
            self.topics_tabs.activate(entity);
            return;
        }

        // Otherwise create a new tab for this connection.
        let name = self
            .connections
            .iter()
            .find(|connection| connection.id == Some(id))
            .map(|connection| connection.name.clone())
            .unwrap_or_default();
        // Not closable: topics tabs mirror the connection state and close
        // only on disconnect, so the tab bar never desyncs from `connected`.
        self.topics_tabs.insert().text(name).data(id).activate();
        self.topics_states.insert(id, TopicsTabState::new());
    }

    /// Close the topics tab for a connection, if open.
    fn close_topics_tab(&mut self, id: isize) {
        let entity = self
            .topics_tabs
            .iter()
            .find(|entity| self.topics_tabs.data::<isize>(*entity) == Some(&id));
        if let Some(entity) = entity {
            self.topics_tabs.remove(entity);
        }
        self.topics_states.remove(&id);
        // Removing the active tab leaves no selection (libcosmic does not
        // auto-activate); pick the first remaining tab so the bar stays
        // visible while other connections are still connected.
        if self.topics_tabs.active_data::<isize>().is_none() {
            let next = self.topics_tabs.iter().next();
            if let Some(next) = next {
                self.topics_tabs.activate(next);
            }
        }
    }

    /// Close every tab (topics and messages) belonging to a connection.
    fn close_connection_tabs(&mut self, id: isize) {
        self.close_topics_tab(id);
        let keys: Vec<(isize, String)> = self
            .messages_tabs
            .iter()
            .filter_map(|entity| self.messages_tabs.data::<MessagesTabKey>(entity))
            .filter(|key| key.connection_id == id)
            .map(|key| (key.connection_id, key.topic_name.clone()))
            .collect();
        for key in keys {
            self.close_messages_tab(key);
        }
    }

    /// The (connection id, topic name) key of the active messages tab, if any.
    fn active_messages_key(&self) -> Option<(isize, String)> {
        self.messages_tabs
            .active_data::<MessagesTabKey>()
            .map(|key| (key.connection_id, key.topic_name.clone()))
    }

    /// The messages state of the active tab, if any.
    fn active_messages_state(&self) -> Option<&MessagesTabState> {
        let key = self.active_messages_key()?;
        self.messages_states.get(&key)
    }

    /// Mutable messages state of the active tab, if any.
    fn active_messages_state_mut(&mut self) -> Option<&mut MessagesTabState> {
        let key = self.active_messages_key()?;
        self.messages_states.get_mut(&key)
    }

    /// Rebuild the active messages tab's list content.
    ///
    /// The iced list reuses its tree state across tab switches and page
    /// remounts (list widgets are matched by type only — they have no id).
    /// Whenever a different tab becomes active or the messages page is
    /// (re)mounted, the content must be rebuilt — marked new — so the list
    /// recomputes its layout from scratch instead of indexing stale offsets
    /// and visible-layout indices left over from a different (possibly
    /// larger) row set. See [`messages::MessagesTabState::refresh_content`].
    fn refresh_active_messages(&mut self) {
        if let Some(state) = self.active_messages_state_mut() {
            state.refresh_content();
        }
    }

    /// Open (or activate) the messages tab for a topic of a connection, then
    /// switch to the Messages page. No automatic fetch (krust-faithful).
    fn open_messages_tab(
        &mut self,
        connection_id: isize,
        topic_name: String,
    ) -> Task<cosmic::Action<Message>> {
        // Activate the existing tab, if present.
        let existing = self.messages_tabs.iter().find(|entity| {
            self.messages_tabs
                .data::<MessagesTabKey>(*entity)
                .map(|data| data.connection_id == connection_id && data.topic_name == topic_name)
                .unwrap_or(false)
        });
        if let Some(entity) = existing {
            self.messages_tabs.activate(entity);
            return self.activate_page(Page::Messages);
        }

        // Otherwise build a fresh tab state for this topic.
        let Some(connection) = self
            .connections
            .iter()
            .find(|connection| connection.id == Some(connection_id))
            .cloned()
        else {
            return Task::none();
        };
        // Topics do not need to exist in the database: prefer the persisted
        // row (cache settings + favourite flag), falling back to a fresh
        // default so any listed topic can open a messages tab (krust's
        // messages_page.rs does `find_topic(..).or(Some(topic))`).
        let mut repository = Repository::new();
        let topic = repository
            .find_topic(connection_id, &topic_name)
            .unwrap_or_else(|| KrustTopic {
                connection_id: Some(connection_id),
                name: topic_name.clone(),
                favourite: Some(false),
                ..Default::default()
            });
        let formatter = self.settings.timestamp_formatter();
        let state = MessagesTabState::new(connection, topic, &formatter);
        let tab_name = format!(
            "[{}] {}",
            self.connections
                .iter()
                .find(|c| c.id == Some(connection_id))
                .map(|c| c.name.clone())
                .unwrap_or_default(),
            topic_name
        );
        self.messages_tabs
            .insert()
            .text(tab_name)
            .closable()
            .data(MessagesTabKey {
                connection_id,
                topic_name: topic_name.clone(),
            })
            .activate();
        self.messages_states
            .insert((connection_id, topic_name), state);
        self.activate_page(Page::Messages)
    }

    /// Close the messages tab for a topic, if open.
    fn close_messages_tab(&mut self, key: (isize, String)) {
        // Closing the active tab may leave a different tab active; that tab's
        // list must not keep the closed tab's stale tree state.
        let was_active = self
            .active_messages_key()
            .is_some_and(|active| active == key);
        let entity = self.messages_tabs.iter().find(|entity| {
            self.messages_tabs
                .data::<MessagesTabKey>(*entity)
                .map(|data| data.connection_id == key.0 && data.topic_name == key.1)
                .unwrap_or(false)
        });
        if let Some(entity) = entity {
            self.messages_tabs.remove(entity);
        }
        self.messages_states.remove(&key);
        // Removing the active tab leaves no selection (libcosmic does not
        // auto-activate); pick the first remaining tab so the bar stays
        // visible while other topics are still open.
        if self.messages_tabs.active_data::<MessagesTabKey>().is_none() {
            let next = self.messages_tabs.iter().next();
            if let Some(next) = next {
                self.messages_tabs.activate(next);
            }
        }
        if was_active {
            self.refresh_active_messages();
        }
    }

    /// Fetch messages for the active messages tab.
    fn fetch_messages(&mut self) -> Task<cosmic::Action<Message>> {
        let Some(key) = self.active_messages_key() else {
            return Task::none();
        };
        let (connection_id, topic_name) = key.clone();

        let Some(state) = self.messages_states.get_mut(&key) else {
            return Task::none();
        };

        // The topic cache DB tolerates a single connection at a time
        // (locking_mode=EXCLUSIVE). Never start a second fetch while one is
        // still running: it would open a concurrent connection and panic with
        // "database is locked".
        if state.fetching {
            return Task::none();
        }
        state.fetching = true;

        // A fresh cancellation token per fetch.
        let token = CancellationToken::new();
        state.token = token.clone();

        // The refresh flag is one-shot: the request consumes it and the
        // stored mode resets to a plain cached read (krust semantics).
        let mode = state.mode;
        state.mode = match state.mode {
            MessagesMode::Live => MessagesMode::Live,
            MessagesMode::Cached { .. } => MessagesMode::Cached { refresh: false },
        };

        // Cached mode maps the client-side sort to a SQL order.
        let search_order = if matches!(mode, MessagesMode::Cached { .. }) {
            state.sort.map(|(category, ascending)| MessagesSearchOrder {
                column: messages::cache_order_column(category).to_string(),
                order: if ascending { "ASC" } else { "DESC" }.to_string(),
            })
        } else {
            None
        };

        let search = if state.search.is_empty() {
            None
        } else {
            Some(state.search.clone())
        };

        // Register the task; the broadcast drives the task manager + status.
        let task = BackendTask::new(
            TaskVariant::FetchMessages,
            Some(topic_name.clone()),
            Some(token.clone()),
        );
        emit_task(TaskEvent::AddTask(task.clone()));

        let request = MessagesRequest {
            task: Some(task),
            mode,
            connection: state.connection.clone(),
            topic: state.topic.clone(),
            page_size: state.page_size,
            page: state.page as isize,
            search_order,
            search,
            search_scope: state.search_scope,
            fetch: state.fetch_type,
            max_messages: state.max_messages as i64,
            cache: state.cache_settings.clone(),
        };

        cosmic::task::future(async move {
            match MessagesWorker::new().get_messages(&request).await {
                Ok(response) => Message::MessagesFetched {
                    connection_id,
                    topic_name,
                    response,
                },
                Err(err) => Message::MessagesError {
                    connection_id,
                    topic_name,
                    message: err.to_string(),
                },
            }
        })
    }

    /// Count the total messages of the active topic (live mode).
    fn refresh_total_counter(&mut self) -> Task<cosmic::Action<Message>> {
        let Some(key) = self.active_messages_key() else {
            return Task::none();
        };
        let (connection_id, topic_name) = key.clone();

        let Some(state) = self.messages_states.get_mut(&key) else {
            return Task::none();
        };

        let request = MessagesTotalCounterRequest {
            connection: state.connection.clone(),
            topic: state.topic.clone(),
        };

        self.status_show(Some(fl!("counting-messages")), None);

        cosmic::task::future(async move {
            let total = MessagesWorker::new()
                .count_messages(&request)
                .await
                .unwrap_or_default();
            Message::MessagesTotalCounted {
                connection_id,
                topic_name,
                total,
            }
        })
    }

    /// Change the cached page by `delta`, clamped to the valid range, then
    /// refetch.
    fn messages_page_delta(&mut self, delta: isize) -> Task<cosmic::Action<Message>> {
        let Some(key) = self.active_messages_key() else {
            return Task::none();
        };
        let Some(state) = self.messages_states.get_mut(&key) else {
            return Task::none();
        };
        let last = messages::last_page(state).max(1);
        let new_page = (state.page as isize + delta).clamp(1, last);
        state.page = new_page as usize;
        state.page_input = new_page.to_string();
        self.fetch_messages()
    }

    /// Refresh a messages tab after its topic's cache changed on disk.
    fn refresh_messages_tab(&mut self, connection_id: isize, topic_name: String) {
        let mut repository = Repository::new();
        let Some(topic) = repository.find_topic(connection_id, &topic_name) else {
            return;
        };

        let Some(state) = self
            .messages_states
            .get_mut(&(connection_id, topic_name.clone()))
        else {
            return;
        };
        state.topic = topic.clone();
        state.cache_settings = topic.cached.clone();
        // If the cache was destroyed, fall back to live mode.
        if topic.cached.is_none() && !matches!(state.mode, MessagesMode::Live) {
            state.mode = MessagesMode::Live;
        }
    }

    /// Activate a navigation page programmatically, updating the window title.
    fn activate_page(&mut self, page: Page) -> Task<cosmic::Action<Message>> {
        let entity = self
            .nav
            .iter()
            .find(|entity| self.nav.data::<Page>(*entity) == Some(&page));
        if let Some(entity) = entity {
            self.nav.activate(entity);
            // Remounting the messages page gives the list a fresh tree
            // state; rebuild the active tab's content so it recomputes from
            // scratch (refresh_active_messages).
            if page == Page::Messages {
                self.refresh_active_messages();
            }
        }
        self.update_title()
    }

    /// Show the status banner, creating the state when idle.
    fn status_show(&mut self, text: Option<String>, mode: Option<status_bar::StatusBarMode>) {
        match &mut self.status {
            Some(status) => status.start_with_info(text, mode),
            None => {
                let mut status = status_bar::State::new();
                status.start_with_info(text, mode);
                self.status = Some(status);
            }
        }
    }

    /// Stop the status banner with lingering info; a no-op when idle. When a
    /// banner is shown, this schedules [`Message::StatusHideBanner`] after the
    /// linger timeout, mirroring krust's `timeout_add_once(2s, LateHide)`.
    fn status_stop(
        &mut self,
        text: Option<String>,
        mode: Option<status_bar::StatusBarMode>,
    ) -> Task<cosmic::Action<Message>> {
        let shown = self
            .status
            .as_mut()
            .is_some_and(|status| status.stop_with_info(text, mode));
        if shown {
            cosmic::task::future(async move {
                tokio::time::sleep(LINGER).await;
                Message::StatusHideBanner
            })
        } else {
            Task::none()
        }
    }

    /// List the topics of a connection into its tab.
    fn refresh_topics(&mut self, connection_id: isize) -> Task<cosmic::Action<Message>> {
        let Some(connection) = self
            .connections
            .iter()
            .find(|connection| connection.id == Some(connection_id))
            .cloned()
        else {
            return Task::none();
        };

        self.status_show(Some(fl!("connecting")), None);

        cosmic::task::future(async move {
            let backend = KafkaBackend::new(&connection);
            match backend.list_topics().await {
                Ok(topics) => Message::TopicsListed {
                    connection_id,
                    topics,
                },
                Err(err) => {
                    let (message, disconnect) = match &err {
                        ExternalError::KafkaUnexpectedError(KafkaError::MetadataFetch(_)) => {
                            (fl!("broker-unreachable"), true)
                        }
                        _ => (err.to_string(), false),
                    };
                    Message::TopicsError {
                        connection_id,
                        message,
                        disconnect,
                    }
                }
            }
        })
    }

    /// Merge listed topics with persisted data and rebuild the tab.
    fn on_topics_listed(
        &mut self,
        connection_id: isize,
        topics: Vec<KrustTopic>,
    ) -> Task<cosmic::Action<Message>> {
        let hide = self.status_stop(
            Some(fl!("topics-listed")),
            Some(status_bar::StatusBarMode::Info),
        );

        // Persisted favourite/cache flags, keyed by topic name.
        let mut repository = Repository::new();
        let persisted: HashMap<String, KrustTopic> = repository
            .find_topics_by_connection(connection_id)
            .unwrap_or_default()
            .into_iter()
            .map(|topic| (topic.name.clone(), topic))
            .collect();

        let mut rows: Vec<TopicRow> = topics
            .into_iter()
            .filter(|topic| !topic.name.starts_with("__"))
            .map(|mut topic| {
                if let Some(persisted) = persisted.get(&topic.name) {
                    topic.favourite = persisted.favourite;
                    topic.cached = persisted.cached.clone();
                }
                TopicRow::from(&topic)
            })
            .collect();

        // Favourites first, then name (krust's default order).
        rows.sort_by(|a, b| {
            b.favourite
                .cmp(&a.favourite)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });

        if let Some(state) = self.topics_states.get_mut(&connection_id) {
            state.rows = rows;
            state.rebuild();
        }
        hide
    }

    /// Toggle the favourite flag of a topic and persist it.
    fn toggle_favourite(&mut self, connection_id: isize, name: &str) {
        let mut repository = Repository::new();
        if let Some(mut topic) = repository.find_topic(connection_id, &name.to_string()) {
            topic.favourite = Some(!topic.favourite.unwrap_or(false));
            if let Err(err) = repository.save_topic(connection_id, &topic) {
                error!("failed to persist favourite for {name}: {err}");
            }
        } else {
            let topic = KrustTopic {
                connection_id: Some(connection_id),
                name: name.to_string(),
                favourite: Some(true),
                ..Default::default()
            };
            if let Err(err) = repository.save_topic(connection_id, &topic) {
                error!("failed to persist favourite for {name}: {err}");
            }
        }

        // Update the in-memory row and rebuild so favourites re-sort.
        if let Some(state) = self.topics_states.get_mut(&connection_id) {
            if let Some(row) = state.rows.iter_mut().find(|row| row.name == name) {
                row.favourite = !row.favourite;
            }
            state.rebuild();
        }
    }

    /// Delete a topic, then refresh its connection's topics.
    fn delete_topic(
        &mut self,
        connection_id: isize,
        name: String,
    ) -> Task<cosmic::Action<Message>> {
        let Some(connection) = self
            .connections
            .iter()
            .find(|connection| connection.id == Some(connection_id))
            .cloned()
        else {
            return Task::none();
        };

        cosmic::task::future(async move {
            let backend = KafkaBackend::new(&connection);
            match backend.delete_topic(name).await {
                Ok(_) => Message::TopicDeleted { connection_id },
                Err(err) => Message::TopicError {
                    message: err.to_string(),
                },
            }
        })
    }

    /// Handle control messages from the send messages dialog.
    fn on_send_form(&mut self, message: SendFormMessage) -> Task<cosmic::Action<Message>> {
        if let SendFormMessage::Send = &message {
            return self.send_messages_from_form();
        }
        let Some(form) = &mut self.send_form else {
            return Task::none();
        };
        match message {
            SendFormMessage::PartitionSelected(index) => form.partition_selected = index,
            SendFormMessage::ToggleMultiple(value) => form.is_multiple = value,
            SendFormMessage::MultiFormatSet(index) => {
                let formats = send_dialog::MultiFormat::all();
                if let Some(format) = formats.get(index) {
                    form.multi_format = *format;
                }
            }
            SendFormMessage::Separator(value) => form.separator = value,
            SendFormMessage::HeaderName(value) => form.header_name = value,
            SendFormMessage::HeaderValue(value) => form.header_value = value,
            SendFormMessage::AddHeader => {
                if !form.header_name.trim().is_empty() {
                    form.headers.push(KrustHeader {
                        key: form.header_name.trim().to_string(),
                        value: Some(form.header_value.clone()),
                    });
                    form.header_name.clear();
                    form.header_value.clear();
                }
            }
            SendFormMessage::RemoveHeader(index) => {
                if index < form.headers.len() {
                    form.headers.remove(index);
                }
            }
            SendFormMessage::KeyEdited(action) => form.key_content.perform(action),
            SendFormMessage::ValueEdited(action) => form.value_content.perform(action),
            SendFormMessage::Send => {}
        }
        Task::none()
    }

    /// Build and send the messages composed in the send dialog, then close it.
    fn send_messages_from_form(&mut self) -> Task<cosmic::Action<Message>> {
        let Some(form) = self.send_form.take() else {
            return Task::none();
        };
        let messages = send_dialog::build_messages(&form);
        if messages.is_empty() {
            self.send_form = Some(form);
            return Task::none();
        }
        let multiple = form.is_multiple;
        let connection = form.connection.clone();
        let topic_name = form.topic_name.clone();
        drop(form);

        self.dialog = None;

        let task = BackendTask::new(TaskVariant::SendMessages, Some(topic_name.clone()), None);
        emit_task(TaskEvent::AddTask(task.clone()));
        self.status_show(Some(fl!("sending-messages")), None);

        cosmic::task::future(async move {
            let failed = KafkaBackend::new(&connection)
                .send_messages(&topic_name, &messages, Some(task))
                .await;
            Message::SendFinished { multiple, failed }
        })
    }

    /// Handle a control message from the cache settings dialog.
    fn on_cache_settings_form(
        &mut self,
        message: CacheSettingsFormMessage,
    ) -> Task<cosmic::Action<Message>> {
        match message {
            CacheSettingsFormMessage::PageSizeSet(index) => {
                if let Some(form) = self.cache_settings_form.as_mut() {
                    form.page_size_index = index;
                }
            }
            CacheSettingsFormMessage::FetchModeSet(index) => {
                let mode = cache_settings_dialog::FETCH_MODES
                    .get(index)
                    .copied()
                    .unwrap_or_default();
                if let Some(form) = self.cache_settings_form.as_mut() {
                    form.fetch_mode = mode;
                }
            }
            CacheSettingsFormMessage::FetchCount(value) => {
                if let Some(form) = self.cache_settings_form.as_mut() {
                    form.fetch_count = value;
                }
            }
            CacheSettingsFormMessage::DateFromChanged(value) => {
                if let Some(form) = self.cache_settings_form.as_mut() {
                    form.date_from = value;
                }
            }
            CacheSettingsFormMessage::DateToChanged(value) => {
                if let Some(form) = self.cache_settings_form.as_mut() {
                    form.date_to = value;
                }
            }
            CacheSettingsFormMessage::RefreshCount => {
                let Some(state) = self.active_messages_state() else {
                    return Task::none();
                };
                let connection = state.connection.clone();
                let topic_name = state.topic_name.clone();
                return cosmic::task::future(async move {
                    let kafka = KafkaBackend::new(&connection);
                    let topic = kafka
                        .topic_message_count(&topic_name, Some(KafkaFetch::Oldest), None, None)
                        .await;
                    Message::CacheSettingsCountLoaded {
                        total: topic.total.unwrap_or(0),
                        partitions: topic.partitions.len(),
                    }
                });
            }
            CacheSettingsFormMessage::CopyName => {
                let text = self
                    .cache_settings_form
                    .as_ref()
                    .map(|form| form.topic.name.clone())
                    .unwrap_or_default();
                return Task::batch([
                    self.status_stop(Some(fl!("copied")), None),
                    cosmic::iced::clipboard::write(text),
                ]);
            }
            CacheSettingsFormMessage::CopyPartitions => {
                // Copies the value shown in the status group, like krust.
                let text = self
                    .cache_settings_form
                    .as_ref()
                    .map(|form| {
                        form.status_partitions
                            .map(|count| count.to_string())
                            .unwrap_or_default()
                    })
                    .unwrap_or_default();
                return Task::batch([
                    self.status_stop(Some(fl!("copied")), None),
                    cosmic::iced::clipboard::write(text),
                ]);
            }
            CacheSettingsFormMessage::CopyCount => {
                let text = self
                    .cache_settings_form
                    .as_ref()
                    .and_then(|form| form.status_count)
                    .map(|count| count.to_string())
                    .unwrap_or_default();
                return Task::batch([
                    self.status_stop(Some(fl!("copied")), None),
                    cosmic::iced::clipboard::write(text),
                ]);
            }
            CacheSettingsFormMessage::Apply => return self.on_cache_settings_apply(),
        }
        Task::none()
    }

    /// Save the cache settings, drop the stale cached messages and refetch.
    fn on_cache_settings_apply(&mut self) -> Task<cosmic::Action<Message>> {
        let Some(form) = self.cache_settings_form.take() else {
            return Task::none();
        };
        let Some(connection_id) = form.connection.id else {
            self.cache_settings_form = Some(form);
            return Task::none();
        };
        let topic_name = form.topic.name.clone();

        let cache = KrustTopicCache {
            connection_id,
            topic_name: topic_name.clone(),
            fetch_mode: cache_settings_dialog::build_fetch_mode(&form),
            default_page_size: form.page_size_index as u16,
            last_updated: Some(chrono::Utc::now().timestamp_millis()),
        };

        let mut repository = Repository::new();
        if let Err(err) = repository.save_topic_cache(connection_id, topic_name.clone(), &cache) {
            self.cache_settings_form = Some(form);
            self.dialog = Some(DialogKind::Error(err.to_string()));
            return Task::none();
        }

        // Drop the stale cached messages; they are rebuilt on the next fetch.
        MessagesWorker::new().cleanup_messages(&MessagesCleanupRequest {
            connection_id,
            topic_name: topic_name.clone(),
            refresh: false,
        });

        // Reflect the new settings in the active tab and refetch when cached.
        let mut refetch = false;
        if let Some(state) = self.active_messages_state_mut()
            && state.topic_name == topic_name
        {
            let default_page_size = cache.default_page_size;
            state.cache_settings = Some(cache.clone());
            state.topic.cached = Some(cache);
            state.page_size = AVAILABLE_PAGE_SIZES
                .get(default_page_size as usize)
                .copied()
                .unwrap_or(state.page_size);
            refetch = matches!(state.mode, MessagesMode::Cached { .. });
            if refetch {
                // The cached messages were just destroyed and the refetch
                // rebuilds them: clear the table now so the stale rows are
                // not shown while the cache is rebuilt.
                state.clear_table();
            }
        }

        self.dialog = None;
        let hide = self.status_stop(Some(fl!("cache-settings-applied")), None);

        if refetch {
            return Task::batch([hide, self.fetch_messages()]);
        }
        hide
    }

    /// Handle messages from the create topic dialog.
    fn on_create_topic_form(
        &mut self,
        message: CreateTopicFormMessage,
    ) -> Task<cosmic::Action<Message>> {
        match message {
            CreateTopicFormMessage::Name(name) => self.create_topic_form.name = name,
            CreateTopicFormMessage::Partitions(value) => {
                self.create_topic_form.partitions = value;
            }
            CreateTopicFormMessage::Replicas(value) => {
                self.create_topic_form.replicas = value;
            }
            CreateTopicFormMessage::Create => {
                let Some(connection_id) = self.create_topic_connection else {
                    return Task::none();
                };
                // An empty name keeps the dialog open.
                let Some(request) = self.create_topic_form.request() else {
                    return Task::none();
                };
                let Some(connection) = self
                    .connections
                    .iter()
                    .find(|connection| connection.id == Some(connection_id))
                    .cloned()
                else {
                    return Task::none();
                };

                self.status_show(Some(fl!("connecting")), None);

                return cosmic::task::future(async move {
                    let backend = KafkaBackend::new(&connection);
                    match backend.create_topic(&request).await {
                        Ok(_) => Message::TopicCreated {
                            connection_id,
                            error: None,
                        },
                        Err(err) => Message::TopicCreated {
                            connection_id,
                            error: Some(err.to_string()),
                        },
                    }
                });
            }
        }
        Task::none()
    }
}

/// Schedule removal of a task after it lingers long enough to be noticed
/// (krust used a 2-second glib timeout for completed tasks).
fn remove_task_after_linger(id: String) -> Task<cosmic::Action<Message>> {
    cosmic::task::future(async move {
        tokio::time::sleep(LINGER).await;
        Message::TaskRemove { id }
    })
}

/// The page to display in the application.
#[derive(PartialEq, Eq)]
pub enum Page {
    Home,
    Topics,
    Messages,
}

/// The context page to display in the context drawer.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum ContextPage {
    #[default]
    About,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    About,
    Settings,
    AddConnection,
    CacheManager,
    Shortcuts,
    CopyViewerValue,
    CopyTopicName,
    SelectAll,
    Quit,
}

impl menu::action::MenuAction for MenuAction {
    type Message = Message;

    fn message(&self) -> Self::Message {
        match self {
            MenuAction::About => Message::ToggleContextPage(ContextPage::About),
            MenuAction::Settings => Message::OpenDialog(DialogKind::Settings),
            MenuAction::AddConnection => {
                Message::OpenDialog(DialogKind::AddConnection { connection: None })
            }
            MenuAction::CacheManager => Message::CacheManagerOpen,
            MenuAction::Shortcuts => Message::OpenDialog(DialogKind::Shortcuts),
            MenuAction::CopyViewerValue => Message::MessagesViewerCopyValue,
            MenuAction::CopyTopicName => Message::CopyTopicName,
            MenuAction::SelectAll => Message::MessagesSelectAll,
            MenuAction::Quit => Message::Quit,
        }
    }
}
