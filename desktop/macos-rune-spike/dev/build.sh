#!/usr/bin/env bash
# Builds the demo, the minimal app, the TypeScript host and the AppKit reference window in
# release mode, with every download and output under build/macos-rune/ (see env.sh).
#   dev/build.sh [cargo package names...]
set -euo pipefail
source "$(dirname "$0")/env.sh"
ensure_rune
rustup toolchain list | grep -q '^1.99.1' || rustup toolchain install 1.99.1 --profile minimal
cd "$SPIKE_DIR/app"
pkgs=("$@")
[ ${#pkgs[@]} -gt 0 ] || pkgs=(rune-demo rune-min rune-tshost axref)
args=()
for p in "${pkgs[@]}"; do args+=(-p "$p"); done
timeout 3000 nice -n 10 cargo build --release "${args[@]}"
