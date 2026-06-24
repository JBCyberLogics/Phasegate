#!/usr/bin/env sh
set -eu

PREFIX="${PREFIX:-$HOME/.local}"
BIN_DIR="$PREFIX/bin"
mkdir -p "$BIN_DIR"

if command -v cargo >/dev/null 2>&1; then
  cargo install --path "$(dirname "$0")/../cli" --root "$PREFIX"
  echo "Installed phasegate to $BIN_DIR/phasegate"
else
  echo "cargo is required for this source installer" >&2
  exit 1
fi
