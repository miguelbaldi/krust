# Copyright (c) 2025, 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
# this source code is governed by the GPL-3.0 license that can be
# found in the COPYING file.

# List git tags sorted based on semantic versioning
GIT_TAGS=$(git tag --sort=version:refname)

# Get last line of output which returns the
# last tag (most recent version)
GIT_TAG_LATEST=$(echo "$GIT_TAGS" | tail -n 1)

# If no tag found, default to v0.0.0
if [ -z "$GIT_TAG_LATEST" ]; then
  echo "Tag not found, falling back to revision"
  GIT_TAG_LATEST="$(date +%Y%m%d%H%M%S)-$(git rev-parse --short HEAD)"
fi

# Strip prefix 'v' from the tag to easily increment
export GIT_TAG_LATEST=$(echo "$GIT_TAG_LATEST" | sed 's/^v//')

echo $GIT_TAG_LATEST
