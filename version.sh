# Copyright (C) 2025, 2026 Miguel A. Baldi Hörlle <miguel@baldi.dev>
# This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3.
#
# This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.
#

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
