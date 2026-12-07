#!/bin/bash
# Packages a universal (Apple silicon + Intel) build for macOS:
#
#   dist/escribo-<version>-mac-universal.dmg
#
# Without a signing identity the app is ad-hoc signed only, so the first
# launch needs right-click > Open (or System Settings > Privacy & Security >
# Open Anyway). With one, it is signed with the hardened runtime, and with the
# notary credentials too, the dmg is notarized and stapled, so it just opens.
# The website matches the name by suffix (escribo-web: _data/downloads.yml).
#
# Env: SKIP_BUILD=1  package the two target/<triple>/release builds as they are
#      MACOS_SIGN_IDENTITY  a "Developer ID Application: ..." identity in the
#                           keychain (release.yml imports it from secrets)
#      APPLE_API_KEY_PATH, APPLE_API_KEY_ID, APPLE_API_ISSUER
#                           App Store Connect API key for notarization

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

if [ -n "${MACOS_SIGN_IDENTITY:-}" ]; then
  # Notarization requires the hardened runtime and a secure timestamp. The
  # bundle holds a single executable, so signing the bundle covers it.
  codesign --force --options runtime --timestamp --sign "$MACOS_SIGN_IDENTITY" "$APP"
else
  # Apple silicon refuses to run unsigned code at all; an ad-hoc signature is
  # enough for it to start once Gatekeeper is told to allow it.
  codesign --force --deep --sign - "$APP"
fi
codesign --verify --deep --strict --verbose=2 "$APP"

ln -s /Applications "$STAGE/Applications"
DMG="$DIST/escribo-$VERSION-mac-universal.dmg"
rm -f "$DMG"
hdiutil create -volname "escribo" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
rm -rf "$STAGE"

if [ -n "${MACOS_SIGN_IDENTITY:-}" ]; then
  codesign --force --timestamp --sign "$MACOS_SIGN_IDENTITY" "$DMG"
  if [ -n "${APPLE_API_KEY_PATH:-}" ] && [ -n "${APPLE_API_KEY_ID:-}" ] && [ -n "${APPLE_API_ISSUER:-}" ]; then
    # Apple checks the dmg and the app inside it; --wait blocks until it has
    # an answer (usually a few minutes). Stapling attaches the ticket so the
    # first launch works offline.
    xcrun notarytool submit "$DMG" --wait --timeout 30m \
      --key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER"
    xcrun stapler staple "$DMG"
    xcrun stapler validate "$DMG"
    spctl --assess --type open --context context:primary-signature --verbose=2 "$DMG"
  else
    echo "warning: signed but not notarized (no APPLE_API_KEY_* set); Gatekeeper will still warn" >&2
  fi
fi
ls -la "$DMG"
