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
# \r?: on Windows runners git checks files out with CRLF line endings.
perl -0pi -e "s/(name = \"escribo\"\r?\nversion = )\"[^\"]*\"/\${1}\"$VERSION\"/" Cargo.lock
if ! perl -0ne "exit(/name = \"escribo\"\r?\nversion = \"\Q$VERSION\E\"/ ? 0 : 1)" Cargo.lock; then
  echo "could not set the version in Cargo.lock" >&2
  exit 1
fi
echo "escribo $VERSION"
