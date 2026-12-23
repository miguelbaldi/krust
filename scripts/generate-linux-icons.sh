#!/bin/bash
# Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
# this source code is governed by the GPL-3.0 license that can be
# found in the COPYING file.

# Input image
INPUT="../assets/logo.png"
IMAGE_NAME="dev.baldi.krust.png"

# Sizes to generate
SIZES=(16 24 32 48 64 96 128 256 512)

# Check if input file exists
if [ ! -f "$INPUT" ]; then
    echo "Error: $INPUT not found!"
    exit 1
fi

# Loop over sizes
for SIZE in "${SIZES[@]}"; do
    TARGET_DIR="../assets/linux/icons/hicolor/${SIZE}x${SIZE}/apps"
    mkdir -p "$TARGET_DIR"
    magick "$INPUT" -resize "${SIZE}x${SIZE}" -strip PNG32:"$TARGET_DIR/$IMAGE_NAME"
    echo "Created: $TARGET_DIR/$IMAGE_NAME"
done

echo "✅ All linux icons resized and saved."
