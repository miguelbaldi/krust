#!/bin/bash
# Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
# this source code is governed by the GPL-3.0 license that can be
# found in the COPYING file.

set -euo pipefail

# Deprecated for now.
# We should later use it for portable version of Halloy.

EXE_NAME="krust.exe"
TARGET="x86_64-pc-windows-msvc"
KRUST_VERSION=$(grep -q '\..*\.' VERSION && cat VERSION || echo "$(cat VERSION).0")
PROFILE="packaging"

# update package version on Cargo.toml
if ! command -v cargo-set-version &> /dev/null; then
    cargo install cargo-edit
fi
cargo set-version $KRUST_VERSION

# build binary
rustup target add $TARGET
cargo build --profile $PROFILE --locked --target=$TARGET
cp -fp target/$TARGET/$PROFILE/$EXE_NAME target/$PROFILE
