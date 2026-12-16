#!/bin/bash
# Copyright (C) 2024, 2026 Miguel A. Baldi Hörlle <miguel@baldi.dev>
# This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3.
#
# This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.
#


set -euo pipefail

#dnf install -y strace rpm-build

# cargo install cargo-rpm && cargo rpm build
cargo install cargo-generate-rpm
cargo build --release
cp data/images/krust.png .
cp data/images/krust.png icon.png
source version.sh
export rpm_version="$(echo $GIT_TAG_LATEST | sed 's/\-/\_/g' | sed 's/alpha/0/g' | sed 's/beta/1/g')"
echo "Building RPM [version=$rpm_version]..."
cargo generate-rpm --set-metadata="version = '$rpm_version'"
echo "Building AppImage ..."
ls -ltrha
cargo appimage
echo "Listing target ..."
ls -ltrha target/
echo "Listing target/appimage ..."
ls -ltrha target/appimage
