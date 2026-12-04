#!/bin/bash
# Packages a universal (Apple silicon + Intel) build for macOS:
#
#   dist/escribo-<version>-mac-universal.dmg
#
# The app is ad-hoc signed only, not notarized, so the first launch needs
# right-click > Open (or System Settings > Privacy & Security > Open Anyway).
# The website matches the name by suffix (escribo-web: _data/downloads.yml).
#
# Env: SKIP_BUILD=1  package the two target/<triple>/release builds as they are

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
DIST="$ROOT/dist"
TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
TRIPLES=(aarch64-apple-darwin x86_64-apple-darwin)

if [ -z "${SKIP_BUILD:-}" ]; then
  for t in "${TRIPLES[@]}"; do
    rustup target add "$t" >/dev/null
    MACOSX_DEPLOYMENT_TARGET=11.0 cargo build --release --locked --target "$t"
  done
fi

STAGE="$DIST/mac"
APP="$STAGE/escribo.app"
rm -rf "$STAGE" && mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/escribo" \
  "$TARGET_DIR/aarch64-apple-darwin/release/escribo" \
  "$TARGET_DIR/x86_64-apple-darwin/release/escribo"
sed "s/@VERSION@/$VERSION/g" packaging/macos/Info.plist > "$APP/Contents/Info.plist"
cp build/icon.icns "$APP/Contents/Resources/escribo.icns"
printf 'APPL????' > "$APP/Contents/PkgInfo"

# Apple silicon refuses to run unsigned code at all; an ad-hoc signature is
# enough for it to start once Gatekeeper is told to allow it.
codesign --force --deep --sign - "$APP"
codesign --verify --deep --strict "$APP"

ln -s /Applications "$STAGE/Applications"
DMG="$DIST/escribo-$VERSION-mac-universal.dmg"
rm -f "$DMG"
hdiutil create -volname "escribo" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
rm -rf "$STAGE"
ls -la "$DMG"
