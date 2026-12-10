#!/bin/bash
# Copyright (c) 2024, Miguel A. Baldi Hörlle <miguel.horlle@gmail.com>. All rights reserved. Use of
# this source code is governed by the GPL-3.0 license that can be
# found in the COPYING file.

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
