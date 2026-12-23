#!/bin/bash
# Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
# this source code is governed by the GPL-3.0 license that can be
# found in the COPYING file.

set -euo pipefail

ISS_FILE="inno/krust.iss"
KRUST_VERSION=$(grep -q '\..*\.' VERSION && cat VERSION || echo "$(cat VERSION).0")
PROFILE="packaging"
NIGHTLY=0

find_iscc() {
    if [ -n "${ISCC:-}" ]; then
        echo "$ISCC"
    elif command -v iscc &> /dev/null; then
        command -v iscc
    fi
}

for arg in "$@"; do
    case "$arg" in
        --nightly)
            NIGHTLY=1
            ;;
        *)
            echo "Unknown argument: $arg" >&2
            exit 1
            ;;
    esac
done

ISCC_BIN="$(find_iscc)"

if [ -z "$ISCC_BIN" ]; then
    echo "Could not find ISCC.exe. Install Inno Setup 6 or set ISCC to the compiler path." >&2
    exit 1
fi

export KRUST_VERSION
export KRUST_SOURCE_DIR="$PWD"
export KRUST_OUTPUT_DIR="$PWD/target/$PROFILE"

if [ "$NIGHTLY" = "1" ]; then
    DEFAULT_OUTPUT_BASE_FILENAME="krust-nightly-installer"
else
    DEFAULT_OUTPUT_BASE_FILENAME="krust-installer"
fi
export KRUST_OUTPUT_BASE_FILENAME="${KRUST_OUTPUT_BASE_FILENAME:-$DEFAULT_OUTPUT_BASE_FILENAME}"

# build the installer
"$ISCC_BIN" "$ISS_FILE"
