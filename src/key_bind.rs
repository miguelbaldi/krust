// Copyright (c) 2024, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

//! Application key bindings, shared by the menu bar, the shortcuts dialog
//! and the global keyboard-shortcut subscription.

use std::collections::HashMap;

use cosmic::iced::keyboard::Key;
use cosmic::widget::menu::key_bind::{KeyBind, Modifier};

use crate::app::MenuAction;

pub fn key_binds() -> HashMap<KeyBind, MenuAction> {
    let mut key_binds = HashMap::new();

    macro_rules! bind {
        ([$($modifier:ident),* $(,)?], $key:expr, $action:ident) => {{
            key_binds.insert(
                KeyBind {
                    modifiers: vec![$(Modifier::$modifier),*],
                    key: $key,
                },
                MenuAction::$action,
            );
        }};
    }

    bind!([Ctrl], Key::Character("e".into()), Settings);
    bind!([Ctrl], Key::Character("n".into()), AddConnection);
    bind!([Ctrl], Key::Character("h".into()), About);
    bind!([Ctrl], Key::Character("m".into()), CacheManager);
    bind!([Ctrl], Key::Character(",".into()), Shortcuts);
    bind!([Ctrl], Key::Character("q".into()), Quit);
    bind!([Ctrl], Key::Character("a".into()), SelectAll);

    key_binds
}
