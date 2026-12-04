#!/bin/bash
# Packages the release build for Windows (run it in Git Bash on Windows):
#
#   dist/escribo-<version>-windows-installer.exe  (Inno Setup)
#   dist/escribo-<version>-windows-portable.exe   (the bare app)
#
# Both are unsigned for now, so SmartScreen warns on first run. The website
# matches these names by suffix (escribo-web: _data/downloads.yml).
#
# Env: SKIP_BUILD=1  package target/release/escribo.exe as it is
# Needs: Inno Setup 6 (iscc), installed with `choco install innosetup` if missing.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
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
# Git Bash rewrites arguments that start with "/" as paths, turning iscc's
# /Q and /D switches into extra file names ("You may not specify more than one
# script filename"). The paths below are already Windows paths, so turn the
# rewriting off for this call.
MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' "$ISCC" /Q "/DVersion=$VERSION" "/DExe=$(win "$EXE")" "/DOutputDir=$(win "$DIST")" \
  "$(win "$ROOT/packaging/windows/escribo.iss")"

ls -la "$DIST"/escribo-"$VERSION"-windows-*.exe
