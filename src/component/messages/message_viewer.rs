// Copyright (c) 2024, Miguel A. Baldi Hörlle <miguel.horlle@gmail.com>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

use adw::prelude::*;
use relm4::{typed_view::column::TypedColumnView, *};
use sourceview::prelude::*;
use sourceview5::{self as sourceview, SearchContext, SearchSettings, Style};
use tracing::info;

use crate::{
    backend::repository::KrustHeader,
    component::messages::lists::{HeaderNameColumn, HeaderValueColumn},
};

use super::lists::HeaderListItem;

#[derive(Debug)]
pub enum MessageViewerMsg {
    Open(String, Vec<KrustHeader>),
    Clear,
    LiveSearchMessage(String),
    LiveSearchMessageNext,
}

#[derive(Debug)]
pub struct MessageViewerModel {
    headers_wrapper: TypedColumnView<HeaderListItem, gtk::NoSelection>,
    search_settings: SearchSettings,
    search_context: Option<SearchContext>,
}

#[relm4::component(pub)]
impl Component for MessageViewerModel {
    type Init = ();
    type Input = MessageViewerMsg;
    type Output = ();
    type CommandOutput = ();

    view! {
        #[root]
        gtk::Stack {
            add_child = &gtk::Box {
                set_hexpand: true,
                set_vexpand: true,
                set_orientation: gtk::Orientation::Vertical,
                gtk::Box {
                    set_margin_all: 10,
                    set_hexpand: true,
                    set_vexpand: false,
                    set_halign: gtk::Align::End,
                    #[name(message_search_entry)]
                    gtk::SearchEntry {
                        set_hexpand: false,
                        set_halign: gtk::Align::Fill,
                        set_width_chars: 50,
                    }
                },
                #[name = "value_container"]
                gtk::ScrolledWindow {
                    add_css_class: "bordered",
                    set_vexpand: true,
                    set_hexpand: true,
                    set_propagate_natural_height: true,
                    set_overflow: gtk::Overflow::Hidden,
                    set_valign: gtk::Align::Fill,
                    #[name = "value_source_view"]
                    sourceview::View {
                        add_css_class: "file-preview-source",
                        set_cursor_visible: true,
                        set_editable: false,
                        set_monospace: true,
                        set_show_line_numbers: true,
                        set_valign: gtk::Align::Fill,
                    }
                },
            } -> {
                set_title: "Value",
                set_name: "Value",
            },
            add_child = &gtk::Box {
                gtk::ScrolledWindow {
                    set_vexpand: true,
                    set_hexpand: true,
                    set_propagate_natural_width: true,
                    #[local_ref]
                    headers_view -> gtk::ColumnView {
                        set_vexpand: true,
                        set_hexpand: true,
                        set_show_row_separators: true,
                        set_show_column_separators: true,
                    }
                },
            } -> {
                set_title: "Header",
                set_name: "Header",
            },
        }
    }
    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut headers_wrapper = TypedColumnView::<HeaderListItem, gtk::NoSelection>::new();
        headers_wrapper.append_column::<HeaderNameColumn>();
        headers_wrapper.append_column::<HeaderValueColumn>();
        let headers_view = headers_wrapper.view.clone();
        let search_settings = SearchSettings::builder()
            .case_sensitive(false)
            .wrap_around(true)
            //.search_text(search_text)
            .build();
        let model = MessageViewerModel {
            headers_wrapper,
            search_settings,
            search_context: None,
        };
        let widgets = view_output!();
        let sender_search_changed = sender.clone();
        widgets
            .message_search_entry
            .connect_search_changed(move |entry| {
                sender_search_changed.input(MessageViewerMsg::LiveSearchMessage(
                    entry.text().to_string(),
                ));
            });
        widgets
            .message_search_entry
            .connect_activate(move |_entry| {
                sender
                    .clone()
                    .input(MessageViewerMsg::LiveSearchMessageNext);
            });

        let buffer = widgets
            .value_source_view
            .buffer()
            .downcast::<sourceview::Buffer>()
            .expect("sourceview was not backed by sourceview buffer");
        buffer.set_highlight_syntax(true);
        if let Some(scheme) = &sourceview::StyleSchemeManager::new().scheme("oblivion") {
            buffer.set_style_scheme(Some(scheme));
        }

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Self::Input,
        sender: ComponentSender<Self>,
        _: &Self::Root,
    ) {
        match msg {
            MessageViewerMsg::Open(message_text, headers) => {
                let buffer = widgets
                    .value_source_view
                    .buffer()
                    .downcast::<sourceview::Buffer>()
                    .expect("sourceview was not backed by sourceview buffer");

                let valid_json: Result<serde_json::Value, _> =
                    serde_json::from_str(message_text.as_str());
                let (language, formatted_text) = match valid_json {
                    Ok(jt) => (
                        sourceview::LanguageManager::default().language("json"),
                        serde_json::to_string_pretty(&jt).unwrap(),
                    ),
                    Err(_) => (
                        sourceview::LanguageManager::default().language("text"),
                        message_text,
                    ),
                };

                buffer.set_language(language.as_ref());
                buffer.set_text(&formatted_text.clone());
                widgets.value_source_view.queue_allocate();

                self.headers_wrapper.clear();
                for header in headers.iter() {
                    self.headers_wrapper
                        .append(HeaderListItem::new(header.clone()));
                }
            }
            MessageViewerMsg::Clear => {
                widgets.value_source_view.buffer().set_text("");
                widgets.value_source_view.queue_allocate();
                self.headers_wrapper.clear();
            }
            MessageViewerMsg::LiveSearchMessage(search_text) => {
                info!("[SEARCH]Search term: [{}] ", search_text);
                if search_text.is_empty() {
                    // Drop the context: its dispose() removes the found tag
                    // from the buffer, clearing every highlighted section.
                    self.search_settings.set_search_text(None);
                    self.search_context = None;
                    // The selection set by LiveSearchMessageNext survives the
                    // context drop; clear it so no occurrence stays marked.
                    let buffer = widgets
                        .value_source_view
                        .buffer()
                        .downcast::<sourceview::Buffer>()
                        .expect("sourceview was not backed by sourceview buffer");
                    if let Some((start, _end)) = buffer.selection_bounds() {
                        buffer.select_range(&start, &start);
                    }
                } else {
                    self.search_settings
                        .set_search_text(Some(search_text.as_str()));
                    let buffer = widgets
                        .value_source_view
                        .buffer()
                        .downcast::<sourceview::Buffer>()
                        .expect("sourceview was not backed by sourceview buffer");
                    let search_context = SearchContext::builder()
                        .buffer(&buffer)
                        .settings(&self.search_settings)
                        .highlight(true)
                        .match_style(&Style::builder().background("#f5c211").bold(true).build())
                        .build();
                    info!(
                        "[SEARCH]Search term occurences: {}",
                        search_context.occurrences_count(),
                    );
                    self.search_context = Some(search_context);
                }
            }
            MessageViewerMsg::LiveSearchMessageNext => {
                info!("[NEXT]Searching next occurrence...");
                let buffer = widgets
                    .value_source_view
                    .buffer()
                    .downcast::<sourceview::Buffer>()
                    .expect("sourceview was not backed by sourceview buffer");
                let selection = buffer.selection_bounds();
                let result = match self.search_context.clone() {
                    Some(context) => {
                        let forward_result = match selection.clone() {
                            Some((_start, end)) => context.forward(&end),
                            None => {
                                info!("[NEXT]Nothing selected, starting");
                                context.forward(&buffer.start_iter())
                            }
                        };
                        info!(
                            "[NEXT]Search term occurences: {}",
                            context.occurrences_count(),
                        );
                        forward_result
                    }
                    None => {
                        info!("[NEXT]No context, skipping");
                        None
                    }
                };
                if let Some((start, end, is_wrapped)) = result.clone() {
                    info!("[NEXT]Wrappers? {}", is_wrapped);
                    buffer.select_range(&start, &end);
                };
            }
        };

        self.update_view(widgets, sender);
    }
}
