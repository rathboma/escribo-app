#!/bin/bash
# Packages the release build for Windows (run it in Git Bash on Windows):
#
#   dist/escribo-<version>-windows-installer.exe  (Inno Setup)
#   dist/escribo-<version>-windows-portable.exe   (the bare app)
#   dist/escribo-<version>-windows-x64.msi        (WiX, for IT deployment)
#
# This only packages. release.yml signs escribo.exe before running it (with
# SKIP_BUILD=1, so the installers carry the signed exe) and signs what it
# makes afterwards, once the signing secrets exist. The website matches these
# names by suffix (escribo-web: _data/downloads.yml).
#
# Env: SKIP_BUILD=1  package target/release/escribo.exe as it is
# Needs: Inno Setup 6 (iscc), installed with `choco install innosetup` if
#        missing, and WiX v5 (`wix`), installed as a dotnet tool if missing.
#        WiX is pinned to v5: v6 and later need a paid maintenance-fee EULA.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1 | tr -d '\r')"
DIST="$ROOT/dist"
EXE="${CARGO_TARGET_DIR:-$ROOT/target}/release/escribo.exe"

if [ -z "${SKIP_BUILD:-}" ]; then
  cargo build --release --locked
fi
[ -f "$EXE" ] || { echo "no release binary at $EXE" >&2; exit 1; }
mkdir -p "$DIST"

cp "$EXE" "$DIST/escribo-$VERSION-windows-portable.exe"

ISCC="$(command -v iscc || true)"
[ -n "$ISCC" ] || ISCC="/c/Program Files (x86)/Inno Setup 6/ISCC.exe"
[ -x "$ISCC" ] || { echo "Inno Setup (iscc) not found" >&2; exit 1; }
win() { cygpath -w "$1"; }
# Git Bash rewrites /-prefixed arguments into paths; keep iscc's switches as
# they are (the paths are already Windows paths).
MSYS2_ARG_CONV_EXCL='*' "$ISCC" /Q "/DVersion=$VERSION" "/DExe=$(win "$EXE")" "/DOutputDir=$(win "$DIST")" \
  "$(win "$ROOT/packaging/windows/escribo.iss")"

# --- MSI -----------------------------------------------------------------------
WIX_VERSION=5.0.2
if ! command -v wix >/dev/null 2>&1 || ! wix --version 2>/dev/null | grep -q "^$WIX_VERSION"; then
  dotnet tool install --global wix --version "$WIX_VERSION" >/dev/null 2>&1 ||
    dotnet tool update --global wix --version "$WIX_VERSION"
  export PATH="$PATH:$HOME/.dotnet/tools"
fi
# Windows Installer only understands numeric versions: 1.2.3-beta.1 -> 1.2.3.
MSI_VERSION="${VERSION%%-*}"
wix build -arch x64 -d "Version=$MSI_VERSION" -d "Exe=$(win "$EXE")" \
  -o "$(win "$DIST/escribo-$VERSION-windows-x64.msi")" "$(win "$ROOT/packaging/windows/escribo.wxs")"
rm -f "$DIST"/escribo-"$VERSION"-windows-x64.wixpdb

ls -la "$DIST"/escribo-"$VERSION"-windows-*.exe "$DIST"/escribo-"$VERSION"-windows-*.msi
