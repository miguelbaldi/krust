// Copyright (C) 2024, 2025 Miguel A. Baldi Hörlle <miguel@baldi.dev>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.
//

use adw::prelude::*;

pub(crate) fn show_error_alert(parent: &impl IsA<gtk::Widget>, message: String) {
    let alert = adw::AlertDialog::builder()
        .heading_use_markup(true)
        .heading("<span foreground='red'><b>Error</b></span>")
        .title("Error")
        .body(message.as_str())
        .close_response("close")
        .default_response("close")
        .can_close(true)
        .receives_default(true)
        .build();
    alert.add_response("close", "Ok");
    alert.set_response_appearance("close", adw::ResponseAppearance::Destructive);
    alert.present(Some(parent));
}

pub(crate) fn build_confirmation_alert(
    confirmation_label: String,
    message: String,
) -> adw::AlertDialog {
    let confirmation_alert = adw::AlertDialog::builder()
        .heading_use_markup(true)
        .heading("<span foreground='red'><b>Confirmation</b></span>")
        .title("Warning")
        .body(message.as_str())
        .close_response("confirm")
        .default_response("cancel")
        .can_close(true)
        .receives_default(true)
        .build();
    confirmation_alert.add_response("cancel", "Cancel");
    confirmation_alert.add_response("confirm", confirmation_label.as_str());
    confirmation_alert.set_response_appearance("confirm", adw::ResponseAppearance::Destructive);
    confirmation_alert
}
