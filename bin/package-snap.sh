#!/bin/bash
# Prepares dist/snap, a project snapcraft can pack, from the deb that
# bin/package-linux.sh built for this machine:
#
#   bin/package-linux.sh deb
#   bin/package-snap.sh
#   (cd dist/snap && snapcraft pack)      # writes escribo_<version>_<arch>.snap
#
# A snap from outside the Snap Store only installs with --dangerous, so it is
# not a release download: the Store is the way to ship it.

set -euo pipefail

cd "$(dirname "$0")/.."
shopt -s nullglob
debs=(dist/escribo-*.deb)
[ ${#debs[@]} -eq 1 ] || { echo "expected one dist/escribo-*.deb, found ${#debs[@]}" >&2; exit 1; }

rm -rf dist/snap && mkdir -p dist/snap/snap
dpkg-deb -x "${debs[0]}" dist/snap/stage
dpkg-deb -f "${debs[0]}" Version > dist/snap/stage/version
cp packaging/linux/snapcraft.yaml dist/snap/snap/
