#!/bin/bash
# Copyright (C) 2025 Miguel A. Baldi Hörlle <miguel@baldi.dev>
# This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3.
#
# This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.
#


set -euo pipefail

# install system dependencies
apt-get update && apt-get install -y pkg-config libgtk-4-dev libadwaita-1-dev libsasl2-dev libgtksourceview-5-dev openssl curl gcc git build-essential cmake
pkgconf --modversion libadwaita-1
# cargo install cargo-rpm && cargo rpm build
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
cd /mnt
git config --global --add safe.directory /mnt
source ~/.cargo/env
cargo install cargo-deb
cargo build --release
source version.sh
cargo deb --deb-version "$GIT_TAG_LATEST"
