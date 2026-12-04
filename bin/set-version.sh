#!/bin/bash
# Sets the app's version in Cargo.toml and Cargo.lock, so the build reports
# it and `cargo build --locked` still accepts the lockfile.
#
# Usage: bin/set-version.sh 1.2.3
#
# The release workflow runs it with the version from the tag it releases, so
# a release never depends on Cargo.toml having been bumped first.

set -euo pipefail

VERSION="${1:?usage: bin/set-version.sh <version>}"
VERSION="${VERSION#v}"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
  echo "not a version: $VERSION" >&2
  exit 1
fi

cd "$(dirname "$0")/.."
# The first `version =` in Cargo.toml is the package's own. perl, not sed, so
# this runs the same on Linux, macOS and Git Bash on Windows.
perl -0pi -e "s/^version = \".*?\"/version = \"$VERSION\"/m" Cargo.toml
perl -0pi -e "s/(name = \"escribo\"\nversion = )\"[^\"]*\"/\${1}\"$VERSION\"/" Cargo.lock
echo "escribo $VERSION"
